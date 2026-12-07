//! One instance at a time: a named mutex that only the first normal start can hold.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

/// Name of the mutex that marks a running toastdeck. It is local to the user's session.
pub const MUTEX_NAME: &str = "Local\\toastdeck-single-instance";

/// Holds the named mutex. Dropping the guard closes the handle and frees the name.
pub struct Guard {
    /// The mutex handle, closed exactly once in `Drop`.
    handle: HANDLE,
}

impl Drop for Guard {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateMutexW and is closed only here.
        let _ = unsafe { CloseHandle(self.handle) };
    }
}

/// Takes the mutex called `name`. Returns `None` when another guard already holds it or the
/// mutex cannot be created.
pub fn acquire(name: &str) -> Option<Guard> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: no security attributes are given; the name buffer is NUL-terminated and lives
    // for the call. CreateMutexW returns a handle even when the name already exists.
    let handle = unsafe { CreateMutexW(None, false, PCWSTR(wide.as_ptr())) }.ok()?;
    // SAFETY: GetLastError only reads the calling thread's last error code.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY: the handle was just returned by CreateMutexW and is closed only here.
        let _ = unsafe { CloseHandle(handle) };
        return None;
    }
    Some(Guard { handle })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mutex name that no other test or process shares.
    fn unique_name(tag: &str) -> String {
        format!("Local\\toastdeck-test-{}-{tag}", std::process::id())
    }

    #[test]
    fn second_acquire_of_the_same_name_fails() {
        let name = unique_name("same");
        let first = acquire(&name);
        assert!(first.is_some());
        assert!(acquire(&name).is_none());
        drop(first);
    }

    #[test]
    fn acquire_works_again_after_drop() {
        let name = unique_name("again");
        let first = acquire(&name);
        assert!(first.is_some());
        drop(first);
        assert!(acquire(&name).is_some());
    }

    #[test]
    fn different_names_do_not_conflict() {
        let first = acquire(&unique_name("one"));
        let second = acquire(&unique_name("two"));
        assert!(first.is_some() && second.is_some());
    }
}
