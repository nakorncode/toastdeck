---
id: 01
status: done
blocked_by: []
owns: [scripts/make-ico.mjs, scripts/make-ico.test.mjs, assets/icons]
verify: node --test scripts/make-ico.test.mjs
test_first: true
---

# PNG files and a packer produce the ICO

## Goal

`assets/icons/png/` holds seven transparent PNGs of the logo, `scripts/make-ico.mjs` packs PNGs into an ICO, and `assets/icons/toastdeck.ico` is that script's output for the seven files.

## Acceptance

- [x] `node --test scripts/make-ico.test.mjs` passes
- [x] `assets/icons/png/toastdeck-<size>.png` exists for 16, 24, 32, 48, 64, 128 and 256, each with the matching width and height and a transparent corner pixel
- [x] `assets/icons/toastdeck.ico` is byte-identical to the script's output for those seven files

## Notes

Work in the worktree folder you were given. Plain Node (v24), no packages, ES modules (`.mjs`).

`scripts/make-ico.mjs`:
- Export `buildIco(pngBuffers)`: takes an array of Buffers, returns one Buffer. For each PNG check the 8-byte signature `89 50 4E 47 0D 0A 1A 0A`, read width and height as big-endian unsigned 32-bit integers at byte offsets 16 and 20, and throw an `Error` whose message contains `not a PNG` for a bad signature, or `square` when width differs from height, or `256` when the size is above 256. Sort the images by size, ascending. Output: ICONDIR (reserved 0, type 1, count; each field little-endian u16), then one 16-byte ICONDIRENTRY per image (width byte, height byte, both 0 when the size is 256; colour count 0; reserved 0; planes 1 as u16; bit count 32 as u16; bytes of image data as u32; offset of image data from the start of the file as u32), then the PNG bytes in the same order. The first image starts at offset `6 + 16 * count`.
- When run as a script (`import.meta.url` equals the file URL of `process.argv[1]`), `node scripts/make-ico.mjs <out.ico> <a.png> <b.png> ...` reads the PNGs, writes the ICO and prints `wrote <out.ico> with <n> images`. With fewer than two arguments print a usage line to stderr and exit 2.

`scripts/make-ico.test.mjs`: use `node:test` and `node:assert/strict`. Tests: (1) `builds the committed ico`: read the seven PNGs from `assets/icons/png/` in size order, call `buildIco`, assert it equals the bytes of `assets/icons/toastdeck.ico`, assert the header (reserved 0, type 1, count 7), the entry widths `[16,24,32,48,64,128,256]` with 256 stored as 0, and that the bytes at each entry's offset start with the PNG signature and the offsets are strictly increasing; (2) `rejects a non PNG buffer`: `buildIco([Buffer.from('hello')])` throws with `not a PNG`; (3) `rejects a non square PNG`: build a minimal buffer with the PNG signature and an IHDR with width 16 and height 32 and assert the error contains `square`. Paths resolve relative to the test file with `new URL('../assets/icons/...', import.meta.url)`.

Making the PNG files: the logo source is `logos/toastdeck/variant-03-pinned-solid-dark.svg`. Run, in PowerShell, `node C:\Users\nakorncode\.claude\skills\logo-design\scripts\render_png.mjs logos/toastdeck/variant-03-pinned-solid-dark.svg <temp folder outside the repository> 16 24 32 48 64 128 256 --transparent`; it writes files named `variant-03-pinned-solid-dark-<size>.png`. Copy each to `assets/icons/png/toastdeck-<size>.png`. Then run `node scripts/make-ico.mjs assets/icons/toastdeck.ico` followed by the seven PNG paths in ascending size order. Check a corner pixel's alpha is 0 with a tiny throwaway script outside the repository, or by reading the PNG with a tool you have. Write the test first (red), then everything else. Commit nothing.

## Evidence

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

