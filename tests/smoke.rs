#[test]
fn version_matches_manifest() {
    assert_eq!(toastdeck::VERSION, env!("CARGO_PKG_VERSION"));
}

#[test]
fn run_exits_zero() {
    assert_eq!(toastdeck::run(), 0);
}
