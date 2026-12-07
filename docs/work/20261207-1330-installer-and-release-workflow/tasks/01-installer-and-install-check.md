---
id: 01
status: done
blocked_by: []
owns: [installer, scripts/build-installer.ps1, scripts/e2e-installer.ps1]
verify: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
test_first: false
---

# A one-click installer and a check that it installs and removes cleanly

## Goal

`scripts/build-installer.ps1` produces the setup file, and `scripts/e2e-installer.ps1` proves with the
test variant that every file arrives and leaves.

## Acceptance

- [x] The setup file builds with warnings treated as errors.
- [x] The test variant installs into a temporary folder and uninstalls completely.
- [x] The check confirms that the installed-apps entry and the Start menu shortcut did not change.

## Notes

Written by the lead: the script writes registry values and deletes files, and a wrong guard in the
test variant would change this machine.

## Evidence

```text
$ powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
PASS installer: 6 files installed and removed; setup file 802 KB
    Finished `release` profile [optimized] target(s) in 0.03s
exit 0
```
