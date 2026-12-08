fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/toastdeck.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/toastdeck.ico");
        res.set_manifest_file("assets/app.manifest");
        res.set("ProductName", "toastdeck");
        // Windows names the sender of the test notification after this.
        res.set("FileDescription", "toastdeck");
        res.set("LegalCopyright", "Copyright (c) 2026 NakornCode");
        res.set("OriginalFilename", "toastdeck.exe");
        res.compile().expect("failed to embed Windows resources");
    }
}
