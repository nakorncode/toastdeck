---
id: 02
status: done
blocked_by: [01]
owns: [build.rs, Cargo.toml, Cargo.lock, assets/app.manifest, scripts/check-exe-resources.ps1]
verify: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-exe-resources.ps1
test_first: true
---

# The executable embeds the icon, version information and manifest

## Goal

`cargo build --locked` produces `toastdeck.exe` with icon resource id 1, product name `toastdeck`, a version taken from `Cargo.toml` and a per-monitor-v2 manifest, and a script proves it.

## Acceptance

- [x] `scripts/check-exe-resources.ps1` exits 0
- [x] `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [x] `Cargo.toml` lists only `winresource` as a build dependency and no runtime dependency

## Notes

Work in the worktree folder you were given. In every shell set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'` first. `assets/icons/toastdeck.ico` already exists from task 01.

`Cargo.toml`: add `build = "build.rs"` to `[package]` and a section `[build-dependencies]` with `winresource = "0.1"`. Then run `cargo generate-lockfile` is not needed; just let `cargo build` update `Cargo.lock` once, then use `--locked` afterwards.

`build.rs` (at the repository root):
```
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/toastdeck.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/toastdeck.ico");
        res.set_manifest_file("assets/app.manifest");
        res.set("ProductName", "toastdeck");
        res.set("FileDescription", "toastdeck - persistent toast notifications");
        res.set("LegalCopyright", "Copyright (c) 2026 NakornCode");
        res.set("OriginalFilename", "toastdeck.exe");
        res.compile().expect("failed to embed Windows resources");
    }
}
```
If `cargo test` or clippy fails because the resource is linked into the library or test binaries too, fix it with the smallest change that keeps all commands passing (for example emit the link argument only for the binary); report what you changed.

`assets/app.manifest`: an XML assembly manifest (`urn:schemas-microsoft-com:asm.v1`, name `NakornCode.toastdeck`, version `1.0.0.0`) with: `trustInfo` requesting `asInvoker`; `compatibility` listing the Windows 10 and 11 supported OS id `{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}`; `application/windowsSettings` with `dpiAware` set to `true/pm`, `dpiAwareness` set to `PerMonitorV2` and `longPathAware` set to `true` (use the 2005, 2016 and 2017 windowsSettings namespaces as Windows expects).

`scripts/check-exe-resources.ps1` (PowerShell 5 compatible, `$ErrorActionPreference = 'Stop'`, run from the repository root): (1) run `cargo build --locked` and fail if it fails; (2) find the exe at `$env:CARGO_TARGET_DIR\debug\toastdeck.exe`, or `target\debug\toastdeck.exe` when that variable is empty; (3) read `[System.Diagnostics.FileVersionInfo]::GetVersionInfo`: `ProductName` must equal `toastdeck`, `FileDescription` must start with `toastdeck`, `FileVersion` must start with `0.1.0`; (4) load `System.Drawing`, call `[System.Drawing.Icon]::ExtractAssociatedIcon($exe)`, convert to a bitmap, read the pixel at x = width/2, y = 0.69 * height, and require each channel to be within 48 of `0x63, 0x66, 0xF1` (`#6366F1`); (5) read the exe bytes, decode as Latin1 and require the text `PerMonitorV2`. Print one line per check as `ok <name>` or `FAIL <name>: <detail>`, and exit 1 on any failure, 0 otherwise. Write the script first and run it red before the build script exists, then finish.

## Evidence

```text
$ powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-exe-resources.ps1
ok build
ok exe
FAIL product-name: expected 'toastdeck', got ''
FAIL file-description: expected prefix 'toastdeck', got ''
FAIL file-version: expected prefix '0.1.0', got ''
FAIL icon-pixel: pixel #076EC0 at 16,22 is not within 48 of #6366F1
FAIL manifest-per-monitor-v2: PerMonitorV2 not found in the executable
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1132-brand-icon-set)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.36s
exit 1
```

```text
$ powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-exe-resources.ps1
ok build
ok exe
ok product-name
ok file-description
ok file-version
ok icon-pixel (#6366F1 at 16,22)
ok manifest-per-monitor-v2
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
exit 0
```

