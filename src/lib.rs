//! toastdeck keeps Windows toast notifications on screen until you dismiss them.

pub mod anim;
pub mod app;
pub mod autostart;
pub mod bus;
pub mod capture;
pub mod cli;
pub mod deck;
pub mod instance;
pub mod logfile;
pub mod model;
pub mod overlay;
pub mod settings;
pub mod sound;
pub mod theme;
pub mod tray;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs toastdeck with the process arguments and returns the exit code.
pub fn run() -> i32 {
    run_with(std::env::args())
}

/// Runs toastdeck with `args` (the program name first) and returns the exit code.
pub fn run_with<I: IntoIterator<Item = String>>(args: I) -> i32 {
    match cli::parse(args) {
        Ok(cli::Command::Run { corner, demo }) => app::run(corner, demo),
        Ok(cli::Command::DumpToasts { out }) => cli::dump_toasts(out.as_deref()),
        Err(message) => {
            eprintln!("toastdeck: {message}");
            2
        }
    }
}
