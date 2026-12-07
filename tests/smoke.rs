#[test]
fn version_matches_manifest() {
    assert_eq!(toastdeck::VERSION, env!("CARGO_PKG_VERSION"));
}

#[test]
fn unknown_argument_exits_with_usage_code() {
    // `run` itself opens the overlay and never returns, so the smoke test uses the error path.
    let args = ["toastdeck", "--no-such-flag"].map(String::from);
    assert_eq!(toastdeck::run_with(args), 2);
}
