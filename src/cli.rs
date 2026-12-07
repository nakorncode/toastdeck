//! Command line parsing and the `--dump-toasts` developer mode.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};

use crate::bus::Mailbox;
use crate::capture::listener::{read_or_request_access, Capture};
use crate::model::Event;
use crate::overlay::layout::Corner;

/// How often the dump loop drains the mailbox.
const DRAIN_INTERVAL: Duration = Duration::from_millis(100);

/// What the program was asked to do.
#[derive(Debug, PartialEq)]
pub enum Command {
    /// Start the app.
    Run {
        /// Corner the overlay sits in for this run; `None` when `--corner` is absent, so the saved corner is used.
        corner: Option<Corner>,
        /// Whether to show the sample cards.
        demo: bool,
    },
    /// Print captured toasts and access changes, to the console or to a file.
    DumpToasts {
        /// File to append to; the console when `None`.
        out: Option<PathBuf>,
    },
}

/// Parses the arguments. The first element is the program name and is skipped.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let mut args = args.into_iter().skip(1);
    let mut dump = false;
    let mut out_given = false;
    let mut out: Option<PathBuf> = None;
    let mut corner: Option<Corner> = None;
    let mut demo = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dump-toasts" => dump = true,
            "--out" => {
                let Some(path) = args.next() else {
                    return Err("--out needs a file path".to_string());
                };
                out = Some(PathBuf::from(path));
                out_given = true;
            }
            "--corner" => {
                if corner.is_some() {
                    return Err("--corner may be given only once".to_string());
                }
                let Some(name) = args.next() else {
                    return Err(
                        "--corner needs a corner name: top-left, top-right, bottom-left or bottom-right"
                            .to_string(),
                    );
                };
                let Some(parsed) = Corner::parse(&name) else {
                    return Err(format!("unknown corner: {name}"));
                };
                corner = Some(parsed);
            }
            "--demo" => {
                if demo {
                    return Err("--demo may be given only once".to_string());
                }
                demo = true;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if out_given && !dump {
        return Err("--out needs --dump-toasts".to_string());
    }
    if dump {
        if corner.is_some() || demo {
            return Err("--corner and --demo cannot be used with --dump-toasts".to_string());
        }
        Ok(Command::DumpToasts { out })
    } else {
        Ok(Command::Run { corner, demo })
    }
}

/// One console line for an event, or `None` when the event has no line.
pub fn format_event(event: &Event) -> Option<String> {
    match event {
        Event::Push { toast, .. } => {
            let body = toast.body.replace("\r\n", "\n").replace('\n', " / ");
            let app = toast.app_name.as_deref().unwrap_or("-");
            Some(format!(
                "push {} | {} | {} | app={}",
                toast.id, toast.title, body, app
            ))
        }
        Event::Remove(id) => Some(format!("remove {id}")),
        Event::Access(access) => Some(format!("access {}", access.label())),
        Event::AccessRequest { .. } => None,
    }
}

/// Prints captured toasts until the process ends. Returns 2 when the output
/// cannot be opened.
pub fn dump_toasts(out: Option<&Path>) -> i32 {
    let mut sink = match open_sink(out) {
        Ok(sink) => sink,
        Err(error) => {
            eprintln!("toastdeck: cannot open the dump output: {error}");
            return 2;
        }
    };

    let mailbox: Arc<Mailbox<Event>> = Arc::new(Mailbox::new());
    let _capture = Capture::start(Arc::clone(&mailbox));

    loop {
        for event in mailbox.drain() {
            match event {
                // This loop is the UI thread of the decision record: it answers
                // the capture thread's access requests.
                Event::AccessRequest { force, reply } => {
                    let _ = reply.send(read_or_request_access(force));
                }
                other => {
                    if let Some(line) = format_event(&other) {
                        let _ = writeln!(sink, "{line}");
                        let _ = sink.flush();
                    }
                }
            }
        }
        std::thread::sleep(DRAIN_INTERVAL);
    }
}

/// The file to append to, or the parent console's output when `out` is `None`.
fn open_sink(out: Option<&Path>) -> io::Result<Box<dyn Write>> {
    match out {
        Some(path) => {
            let file = OpenOptions::new().create(true).append(true).open(path)?;
            Ok(Box::new(file))
        }
        None => {
            // Fails quietly when there is no parent console; the open below
            // then reports the error.
            let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
            let console = OpenOptions::new().write(true).open("CONOUT$")?;
            Ok(Box::new(console))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CaptureAccess, Toast};
    use std::sync::mpsc;

    fn args(list: &[&str]) -> Vec<String> {
        std::iter::once("toastdeck")
            .chain(list.iter().copied())
            .map(String::from)
            .collect()
    }

    #[test]
    fn no_arguments_runs() {
        assert_eq!(
            parse(args(&[])),
            Ok(Command::Run {
                corner: None,
                demo: false,
            })
        );
    }

    #[test]
    fn corner_flag_sets_the_corner() {
        assert_eq!(
            parse(args(&["--corner", "top-left"])),
            Ok(Command::Run {
                corner: Some(Corner::TopLeft),
                demo: false,
            })
        );
    }

    #[test]
    fn corner_flag_without_value_is_an_error() {
        let error = parse(args(&["--corner"])).unwrap_err();
        assert!(error.contains("--corner"), "{error}");
    }

    #[test]
    fn corner_flag_with_unknown_name_is_an_error() {
        let error = parse(args(&["--corner", "center"])).unwrap_err();
        assert!(error.contains("center"), "{error}");
    }

    #[test]
    fn demo_flag_sets_demo() {
        assert_eq!(
            parse(args(&["--demo"])),
            Ok(Command::Run {
                corner: None,
                demo: true,
            })
        );
        assert!(parse(args(&["--demo", "--demo"])).is_err());
    }

    #[test]
    fn corner_and_demo_in_any_order() {
        let expected = Ok(Command::Run {
            corner: Some(Corner::BottomLeft),
            demo: true,
        });
        assert_eq!(
            parse(args(&["--corner", "bottom-left", "--demo"])),
            expected
        );
        assert_eq!(
            parse(args(&["--demo", "--corner", "bottom-left"])),
            expected
        );
    }

    #[test]
    fn repeated_corner_is_an_error() {
        let error = parse(args(&["--corner", "top-left", "--corner", "top-right"])).unwrap_err();
        assert!(error.contains("--corner"), "{error}");
    }

    #[test]
    fn corner_with_dump_toasts_is_an_error() {
        let error = parse(args(&["--dump-toasts", "--corner", "top-left"])).unwrap_err();
        assert!(error.contains("--dump-toasts"), "{error}");
        let error = parse(args(&["--dump-toasts", "--demo"])).unwrap_err();
        assert!(error.contains("--dump-toasts"), "{error}");
    }

    #[test]
    fn dump_toasts_flag() {
        assert_eq!(
            parse(args(&["--dump-toasts"])),
            Ok(Command::DumpToasts { out: None })
        );
    }

    #[test]
    fn dump_toasts_with_out_path() {
        assert_eq!(
            parse(args(&["--dump-toasts", "--out", "log.txt"])),
            Ok(Command::DumpToasts {
                out: Some(PathBuf::from("log.txt")),
            })
        );
    }

    #[test]
    fn out_without_dump_is_an_error() {
        let error = parse(args(&["--out", "log.txt"])).unwrap_err();
        assert!(error.contains("--out"), "{error}");
    }

    #[test]
    fn out_without_value_is_an_error() {
        let error = parse(args(&["--dump-toasts", "--out"])).unwrap_err();
        assert!(error.contains("--out"), "{error}");
    }

    #[test]
    fn unknown_argument_is_an_error() {
        let error = parse(args(&["--frobnicate"])).unwrap_err();
        assert!(error.contains("--frobnicate"), "{error}");
    }

    #[test]
    fn push_line_shows_title_body_and_app() {
        let mut toast = Toast::captured("7", "Build done", "line one\nline two");
        toast.app_name = Some("CI".to_string());
        let line = format_event(&Event::Push { toast, sound: true });
        assert_eq!(
            line.as_deref(),
            Some("push 7 | Build done | line one / line two | app=CI")
        );
    }

    #[test]
    fn push_line_without_app_shows_a_dash() {
        let toast = Toast::captured("8", "Title", "Body");
        let line = format_event(&Event::Push {
            toast,
            sound: false,
        });
        assert_eq!(line.as_deref(), Some("push 8 | Title | Body | app=-"));
    }

    #[test]
    fn access_line_uses_the_label() {
        let line = format_event(&Event::Access(CaptureAccess::Allowed));
        assert_eq!(line.as_deref(), Some("access capture on"));
    }

    #[test]
    fn remove_line() {
        let line = format_event(&Event::Remove("9".to_string()));
        assert_eq!(line.as_deref(), Some("remove 9"));
    }

    #[test]
    fn access_request_has_no_line() {
        let (reply, _answer) = mpsc::channel();
        let line = format_event(&Event::AccessRequest {
            force: false,
            reply,
        });
        assert_eq!(line, None);
    }
}
