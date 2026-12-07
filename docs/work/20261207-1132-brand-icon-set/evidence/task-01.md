# Evidence of task 01

```text
$ node --test scripts/make-ico.test.mjs
node:internal/modules/esm/resolve:272
    throw new ERR_MODULE_NOT_FOUND(
          ^

Error [ERR_MODULE_NOT_FOUND]: Cannot find module 'G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1132-brand-icon-set\scripts\make-ico.mjs' imported from G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1132-brand-icon-set\scripts\make-ico.test.mjs
    at finalizeResolution (node:internal/modules/esm/resolve:272:11)
    at moduleResolve (node:internal/modules/esm/resolve:879:10)
    at defaultResolve (node:internal/modules/esm/resolve:1006:11)
    at #cachedDefaultResolve (node:internal/modules/esm/loader:705:20)
    at #resolveAndMaybeBlockOnLoaderThread (node:internal/modules/esm/loader:725:38)
    at ModuleLoader.resolveSync (node:internal/modules/esm/loader:763:56)
    at #resolve (node:internal/modules/esm/loader:687:17)
    at ModuleLoader.getOrCreateModuleJob (node:internal/modules/esm/loader:607:35)
    at ModuleJob.syncLink (node:internal/modules/esm/module_job:276:33)
    at ModuleJob.link (node:internal/modules/esm/module_job:381:17) {
  code: 'ERR_MODULE_NOT_FOUND',
  url: 'file:///G:/NakornCode/git/toastdeck/.loom/worktrees/20261207-1132-brand-icon-set/scripts/make-ico.mjs'
}

Node.js v24.22.1
✖ scripts\make-ico.test.mjs (48.2159ms)
ℹ tests 1
ℹ suites 0
ℹ pass 0
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 55.5773

✖ failing tests:

test at scripts\make-ico.test.mjs:1:1
✖ scripts\make-ico.test.mjs (48.2159ms)
  'test failed'
exit 1
```

```text
$ node --test scripts/make-ico.test.mjs
✔ builds the committed ico (6.601ms)
✔ rejects a non PNG buffer (0.4779ms)
✔ rejects a non square PNG (0.2341ms)
ℹ tests 3
ℹ suites 0
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 74.2533
exit 0
```
