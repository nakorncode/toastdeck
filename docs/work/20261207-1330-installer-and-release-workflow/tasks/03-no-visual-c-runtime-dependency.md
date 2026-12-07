---
id: 03
status: done
blocked_by: [01]
owns: [.cargo, scripts/e2e-installer.ps1, docs/work/20261207-1330-installer-and-release-workflow/spec.md]
verify: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
test_first: true
---

# The installed program needs no Visual C++ runtime

## Goal

The setup file works on a clean Windows: the program imports no `VCRUNTIME` library (review finding F3).

## Acceptance

- [x] The installer check fails when the installed program imports a Visual C++ runtime library.
- [x] The release executable links the C runtime statically and the check passes.

## Notes

Written by the lead: one linker flag and one check.

## Evidence

```text
$ powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
    Finished `release` profile [optimized] target(s) in 0.11s
the program needs VCRUNTIME140.dll, which setup does not ship
At 
G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1330-installer-and-release-workflow\scripts\e2e-installer.ps1:86 
char:9
+         throw "the program needs $($Matches[0]), which setup does not ...
+         ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : OperationStopped: (the program nee...p does not ship:String) [], RuntimeException
    + FullyQualifiedErrorId : the program needs VCRUNTIME140.dll, which setup does not ship
 
exit 1
```

```text
$ powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
PASS installer: 6 files installed and removed; setup file 844 KB
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling serde_core v1.0.229
   Compiling windows-link v0.1.3
   Compiling winnow v1.0.5
   Compiling version_check v0.9.5
   Compiling windows-result v0.3.4
   Compiling windows-strings v0.4.2
   Compiling windows-threading v0.1.0
   Compiling toml_parser v1.1.7+spec-1.1.0
   Compiling syn v2.0.119
   Compiling toml_datetime v1.1.3+spec-1.1.0
   Compiling serde_spanned v1.1.3
   Compiling toml v1.2.3+spec-1.1.0
   Compiling winresource v0.1.34
   Compiling windows-implement v0.60.2
   Compiling windows-interface v0.59.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1330-installer-and-release-workflow)
   Compiling windows-core v0.61.2
   Compiling windows-collections v0.2.0
   Compiling windows-numerics v0.2.0
   Compiling windows-future v0.2.1
   Compiling windows v0.61.3
    Finished `release` profile [optimized] target(s) in 34.05s
exit 0
```
