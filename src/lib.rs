//! toastdeck keeps Windows toast notifications on screen until you dismiss them.

pub mod bus;
pub mod capture;
pub mod deck;
pub mod model;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs toastdeck and returns the process exit code.
pub fn run() -> i32 {
    0
}
