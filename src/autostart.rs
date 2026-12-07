//! Start with Windows and process priority.
//!
//! The autostart entry is the `toastdeck` value under the per-user Run key. Tests never touch
//! that key; they write to a private test key instead.

use std::io;
use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE,
    REG_SAM_FLAGS, REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetPriorityClass, SetPriorityClass, ABOVE_NORMAL_PRIORITY_CLASS,
    HIGH_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
};

/// The per-user key that Windows reads at sign-in.
pub const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

/// The value under [`RUN_KEY`] that starts toastdeck.
pub const VALUE_NAME: &str = "toastdeck";

/// Returns the Run value for `exe`: the path wrapped in double quotes.
pub fn run_value(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Turns start with Windows on or off for the current user.
pub fn set_enabled(enabled: bool) -> io::Result<()> {
    if enabled {
        let value = run_value(&std::env::current_exe()?);
        set_enabled_at(RUN_KEY, VALUE_NAME, Some(&value))
    } else {
        set_enabled_at(RUN_KEY, VALUE_NAME, None)
    }
}

/// Writes `value` under `subkey` of HKEY_CURRENT_USER when it is `Some`, and deletes the value
/// when it is `None`. A missing value counts as deleted.
pub fn set_enabled_at(subkey: &str, name: &str, value: Option<&str>) -> io::Result<()> {
    match value {
        Some(value) => write_value(subkey, name, value),
        None => delete_value(subkey, name),
    }
}

/// Returns true when the Run value is present.
pub fn is_enabled() -> bool {
    read_at(RUN_KEY, VALUE_NAME).is_some()
}

/// Reads the string value `name` under `subkey` of HKEY_CURRENT_USER. Returns `None` when the
/// key or the value does not exist.
pub fn read_at(subkey: &str, name: &str) -> Option<String> {
    let key = open_key(subkey, KEY_QUERY_VALUE).ok()?;
    let name_wide = to_wide(name);
    let mut kind = REG_VALUE_TYPE(0);
    let mut size: u32 = 0;
    // SAFETY: the name is NUL-terminated and lives for the call; with no data buffer the call only
    // reports the size. `kind` and `size` are valid out pointers and the key is open.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || kind != REG_SZ {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    let mut filled = size;
    // SAFETY: the buffer holds `filled` bytes, the length the call is told, and it lives for the
    // call. `kind` and `filled` are valid out pointers and the key is open.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&mut kind),
            Some(buffer.as_mut_ptr()),
            Some(&mut filled),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    buffer.truncate(filled as usize);
    let units: Vec<u16> = buffer
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    String::from_utf16(&units[..end]).ok()
}

/// Sets the process priority: high when `high` is true, otherwise normal. High falls back to
/// above normal when Windows refuses it. Never panics.
pub fn apply_priority(high: bool) {
    // SAFETY: GetCurrentProcess returns a pseudo handle that needs no closing.
    let process = unsafe { GetCurrentProcess() };
    if high {
        // SAFETY: the pseudo handle is valid; SetPriorityClass does not take ownership of it.
        if unsafe { SetPriorityClass(process, HIGH_PRIORITY_CLASS) }.is_ok() {
            return;
        }
        // SAFETY: as above.
        let _ = unsafe { SetPriorityClass(process, ABOVE_NORMAL_PRIORITY_CLASS) };
    } else {
        // SAFETY: as above.
        let _ = unsafe { SetPriorityClass(process, NORMAL_PRIORITY_CLASS) };
    }
}

/// Returns the priority class of the current process.
pub fn priority_class() -> u32 {
    // SAFETY: GetCurrentProcess returns a pseudo handle; GetPriorityClass only reads it.
    unsafe { GetPriorityClass(GetCurrentProcess()) }
}

/// An open registry key. Dropping the guard closes the key, on every path.
struct KeyGuard(HKEY);

impl Drop for KeyGuard {
    fn drop(&mut self) {
        // SAFETY: the handle came from RegOpenKeyExW or RegCreateKeyExW and is closed only here.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

/// Encodes `text` as NUL-terminated UTF-16 for the registry calls.
fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Converts a registry status into an I/O error.
fn status_error(status: WIN32_ERROR) -> io::Error {
    io::Error::from_raw_os_error(status.0 as i32)
}

/// Opens `subkey` of HKEY_CURRENT_USER with `access`. Returns the Windows status on failure.
fn open_key(subkey: &str, access: REG_SAM_FLAGS) -> Result<KeyGuard, WIN32_ERROR> {
    let subkey_wide = to_wide(subkey);
    let mut key = HKEY(std::ptr::null_mut());
    // SAFETY: the subkey is NUL-terminated and lives for the call; `key` is a valid out pointer
    // and is read only when the call succeeds.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            None,
            access,
            &mut key,
        )
    };
    if status == ERROR_SUCCESS {
        Ok(KeyGuard(key))
    } else {
        Err(status)
    }
}

/// Creates `subkey` of HKEY_CURRENT_USER when needed and stores `value` as a `REG_SZ` named `name`.
fn write_value(subkey: &str, name: &str, value: &str) -> io::Result<()> {
    let subkey_wide = to_wide(subkey);
    let mut key = HKEY(std::ptr::null_mut());
    // SAFETY: the subkey is NUL-terminated and lives for the call; the class is null, which the
    // API allows; `key` is a valid out pointer and is read only when the call succeeds.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(status_error(status));
    }
    let key = KeyGuard(key);
    let name_wide = to_wide(name);
    let data: Vec<u8> = to_wide(value)
        .iter()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    // SAFETY: the name is NUL-terminated and the data slice holds the NUL-terminated UTF-16
    // value; both live for the call and the key is open.
    let status =
        unsafe { RegSetValueExW(key.0, PCWSTR(name_wide.as_ptr()), None, REG_SZ, Some(&data)) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(status_error(status))
    }
}

/// Deletes the value `name` under `subkey` of HKEY_CURRENT_USER. A missing key or value succeeds.
fn delete_value(subkey: &str, name: &str) -> io::Result<()> {
    let key = match open_key(subkey, KEY_SET_VALUE) {
        Ok(key) => key,
        Err(status) if status == ERROR_FILE_NOT_FOUND => return Ok(()),
        Err(status) => return Err(status_error(status)),
    };
    let name_wide = to_wide(name);
    // SAFETY: the name is NUL-terminated and lives for the call; the key is open.
    let status = unsafe { RegDeleteValueW(key.0, PCWSTR(name_wide.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(status_error(status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::{RegDeleteKeyW, RegDeleteTreeW, HKEY_CURRENT_USER};
    use windows::Win32::System::Threading::{
        ABOVE_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
    };

    /// Every test key lives under this prefix, never under [`RUN_KEY`].
    const TEST_ROOT: &str = "Software\\toastdeck-test\\";

    /// A private test key for one test. It is removed when the value is dropped, and any
    /// leftover from an earlier run is removed when it is created.
    struct TestKey {
        subkey: String,
    }

    impl TestKey {
        fn new(test: &str) -> Self {
            let subkey = format!("{TEST_ROOT}{}-{test}", std::process::id());
            let key = Self { subkey };
            key.remove();
            key
        }

        fn remove(&self) {
            assert!(self.subkey.starts_with(TEST_ROOT));
            let wide: Vec<u16> = self
                .subkey
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            // SAFETY: the subkey is NUL-terminated, lives for the call, and starts with TEST_ROOT,
            // so only the private test key can be deleted here.
            let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr())) };
            assert!(status.is_ok() || status == ERROR_FILE_NOT_FOUND);
        }
    }

    impl Drop for TestKey {
        fn drop(&mut self) {
            self.remove();
            // The shared parent is removed by whichever test finishes last. `RegDeleteKeyW`
            // refuses a key that still has subkeys, so a parallel test is not disturbed.
            let parent: Vec<u16> = TEST_ROOT
                .trim_end_matches('\\')
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            // SAFETY: the name is NUL-terminated, lives for the call and is the private test
            // parent.
            let _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, PCWSTR(parent.as_ptr())) };
        }
    }

    #[test]
    fn run_value_quotes_the_path() {
        let value = run_value(Path::new(r"C:\toastdeck\toastdeck.exe"));
        assert_eq!(value, "\"C:\\toastdeck\\toastdeck.exe\"");
    }

    #[test]
    fn run_value_keeps_spaces() {
        let value = run_value(Path::new(r"C:\My Apps\toast deck.exe"));
        assert_eq!(value, "\"C:\\My Apps\\toast deck.exe\"");
    }

    #[test]
    fn write_then_read_round_trips() {
        let key = TestKey::new("write_then_read_round_trips");
        set_enabled_at(
            &key.subkey,
            VALUE_NAME,
            Some("\"C:\\My Apps\\toastdeck.exe\""),
        )
        .unwrap();
        assert_eq!(
            read_at(&key.subkey, VALUE_NAME).as_deref(),
            Some("\"C:\\My Apps\\toastdeck.exe\"")
        );
    }

    #[test]
    fn delete_removes_the_value() {
        let key = TestKey::new("delete_removes_the_value");
        set_enabled_at(&key.subkey, VALUE_NAME, Some("\"C:\\toastdeck.exe\"")).unwrap();
        set_enabled_at(&key.subkey, VALUE_NAME, None).unwrap();
        assert_eq!(read_at(&key.subkey, VALUE_NAME), None);
    }

    #[test]
    fn delete_of_a_missing_value_succeeds() {
        let key = TestKey::new("delete_of_a_missing_value_succeeds");
        assert!(set_enabled_at(&key.subkey, VALUE_NAME, None).is_ok());
        assert!(set_enabled_at(&key.subkey, VALUE_NAME, None).is_ok());
    }

    #[test]
    fn read_of_a_missing_value_is_none() {
        let key = TestKey::new("read_of_a_missing_value_is_none");
        assert_eq!(read_at(&key.subkey, VALUE_NAME), None);
    }

    #[test]
    fn priority_goes_up_then_back_to_normal() {
        // The priority class is per process and the test binary shares one process, so restore
        // normal priority before any assertion can fail.
        let raised = {
            apply_priority(true);
            priority_class()
        };
        apply_priority(false);
        let restored = priority_class();
        assert!(
            raised == HIGH_PRIORITY_CLASS.0 || raised == ABOVE_NORMAL_PRIORITY_CLASS.0,
            "raised priority was {raised:#x}"
        );
        assert_eq!(restored, NORMAL_PRIORITY_CLASS.0);
    }
}
