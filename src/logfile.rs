//! A small log of toastdeck's own events, kept in the settings folder and bounded in size.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::settings;

/// The file name of the current log, inside the settings folder.
pub const LOG_FILE: &str = "toastdeck.log";

/// The file name of the previous log, kept when the current one is full.
pub const OLD_LOG_FILE: &str = "toastdeck.log.1";

/// The largest size the current log file may reach, in bytes.
pub const MAX_BYTES: u64 = 64 * 1024;

/// The longest line written, newline included, in bytes.
pub const MAX_LINE_BYTES: usize = 512;

/// A local date and time, to the second.
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    /// The four-digit year.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u16,
    /// The day of the month, 1 to 31.
    pub day: u16,
    /// The hour, 0 to 23.
    pub hour: u16,
    /// The minute, 0 to 59.
    pub minute: u16,
    /// The second, 0 to 59.
    pub second: u16,
}

/// Formats one log line as "YYYY-MM-DD HH:MM:SS message\n".
///
/// Every control character of the message becomes one space. The whole line, newline included,
/// is at most [`MAX_LINE_BYTES`] bytes: a longer message is cut on a character boundary.
pub fn format_line(stamp: Stamp, message: &str) -> String {
    let mut line = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} ",
        stamp.year, stamp.month, stamp.day, stamp.hour, stamp.minute, stamp.second
    );
    for c in message.chars() {
        let c = if c.is_control() { ' ' } else { c };
        // One byte is kept for the newline.
        if line.len() + c.len_utf8() + 1 > MAX_LINE_BYTES {
            break;
        }
        line.push(c);
    }
    line.push('\n');
    line
}

/// Appends `line` to `dir/LOG_FILE`, creating `dir` when it is missing.
///
/// When the current file is not empty and `line` would take it past `max_bytes`, the file is
/// renamed to `OLD_LOG_FILE`, replacing an older one. When that rename fails, the current file is
/// emptied instead, so the bound holds.
pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let current = dir.join(LOG_FILE);
    let size = fs::metadata(&current).map_or(0, |meta| meta.len());
    let full = size > 0 && size + line.len() as u64 > max_bytes;
    if full && fs::rename(&current, dir.join(OLD_LOG_FILE)).is_err() {
        // The old file could not be replaced, so the current file is emptied instead.
        File::create(&current)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&current)?;
    file.write_all(line.as_bytes())
}

/// Appends `message` with the local time to the log in the settings folder.
///
/// Does nothing when there is no settings folder or when the write fails: the log never stops
/// the application, and it never prints or panics.
pub fn write(message: &str) {
    let Some(dir) = settings::settings_dir() else {
        return;
    };
    // SAFETY: GetLocalTime takes no arguments and returns a SYSTEMTIME by value.
    let now = unsafe { GetLocalTime() };
    let stamp = Stamp {
        year: now.wYear,
        month: now.wMonth,
        day: now.wDay,
        hour: now.wHour,
        minute: now.wMinute,
        second: now.wSecond,
    };
    let _ = append_to(&dir, &format_line(stamp, message), MAX_BYTES);
}

/// Adds a panic hook that logs the source location of a panic, then runs the previous hook.
///
/// The panic message and payload are not logged, because they can quote notification text.
pub fn log_panics() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        match info.location() {
            Some(location) => write(&format!("panic at {}:{}", location.file(), location.line())),
            None => write("panic at an unknown place"),
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// A unique folder for one test, removed when the guard is dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Scratch {
            let path = std::env::temp_dir().join(format!(
                "toastdeck-logfile-test-{}-{test}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            Scratch(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn stamp() -> Stamp {
        Stamp {
            year: 2026,
            month: 1,
            day: 2,
            hour: 3,
            minute: 4,
            second: 5,
        }
    }

    #[test]
    fn format_line_uses_zero_padded_fields() {
        assert_eq!(format_line(stamp(), "hello"), "2026-01-02 03:04:05 hello\n");
    }

    #[test]
    fn format_line_replaces_control_characters_with_spaces() {
        assert_eq!(
            format_line(stamp(), "a\tb\nc\r\u{0}d"),
            "2026-01-02 03:04:05 a b c  d\n"
        );
    }

    #[test]
    fn format_line_cuts_a_long_multibyte_message_on_a_character_boundary() {
        // Each Thai character takes three bytes; the 20-byte head and the newline leave 491 bytes.
        let message = "ก".repeat(300);
        let line = format_line(stamp(), &message);
        assert!(line.len() <= MAX_LINE_BYTES);
        assert!(line.ends_with('\n'));
        assert!(line.starts_with("2026-01-02 03:04:05 "));
        assert_eq!(line.len(), 510);
        assert!(line[20..line.len() - 1].chars().all(|c| c == 'ก'));
    }

    #[test]
    fn append_creates_the_folder_and_appends_twice() {
        let scratch = Scratch::new("append_creates_the_folder_and_appends_twice");
        let dir = scratch.0.join("nested");
        append_to(&dir, "one\n", MAX_BYTES).expect("first append");
        append_to(&dir, "two\n", MAX_BYTES).expect("second append");
        assert_eq!(
            fs::read_to_string(dir.join(LOG_FILE)).expect("read log"),
            "one\ntwo\n"
        );
        assert!(!dir.join(OLD_LOG_FILE).exists());
    }

    #[test]
    fn rotation_moves_the_full_file_and_replaces_an_older_one() {
        let scratch = Scratch::new("rotation_moves_the_full_file_and_replaces_an_older_one");
        fs::create_dir_all(&scratch.0).expect("create scratch folder");
        fs::write(scratch.0.join(OLD_LOG_FILE), "stale\n").expect("write old file");
        append_to(&scratch.0, "aaaa\n", 10).expect("first append");
        append_to(&scratch.0, "bbbb\n", 10).expect("second append fills the limit exactly");
        append_to(&scratch.0, "cccc\n", 10).expect("third append rotates");
        assert_eq!(
            fs::read_to_string(scratch.0.join(OLD_LOG_FILE)).expect("read old log"),
            "aaaa\nbbbb\n"
        );
        assert_eq!(
            fs::read_to_string(scratch.0.join(LOG_FILE)).expect("read log"),
            "cccc\n"
        );
    }

    #[test]
    fn many_lines_keep_both_files_within_the_limit() {
        let scratch = Scratch::new("many_lines_keep_both_files_within_the_limit");
        let limit = 200;
        for i in 0..500 {
            let line = format_line(stamp(), &format!("message number {i}"));
            append_to(&scratch.0, &line, limit).expect("append");
        }
        let current = fs::metadata(scratch.0.join(LOG_FILE)).expect("current log");
        let old = fs::metadata(scratch.0.join(OLD_LOG_FILE)).expect("old log");
        assert!(current.len() <= limit);
        assert!(old.len() <= limit);
        assert!(old.len() > 0);
    }

    #[test]
    fn a_failed_rename_empties_the_current_file() {
        let scratch = Scratch::new("a_failed_rename_empties_the_current_file");
        fs::create_dir_all(scratch.0.join(OLD_LOG_FILE)).expect("a folder in place of the old log");
        append_to(&scratch.0, "aaaa\n", 10).expect("first append");
        append_to(&scratch.0, "bbbbbb\n", 10).expect("second append after a failed rename");
        assert_eq!(
            fs::read_to_string(scratch.0.join(LOG_FILE)).expect("read log"),
            "bbbbbb\n"
        );
        assert!(scratch.0.join(OLD_LOG_FILE).is_dir());
    }
}
