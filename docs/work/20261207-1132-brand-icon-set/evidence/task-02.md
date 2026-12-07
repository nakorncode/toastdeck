# Evidence of task 02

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
