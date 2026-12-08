---
id: 01
status: open
blocked_by: []
owns: [logos/toastdeck, assets/icons, scripts/check-exe-resources.ps1]
---

# Render the icon from a tight crop

## Goal

The program, installer and tray icon art fills nearly the whole canvas.

## Acceptance

- [ ] An icon SVG with a cropped viewBox sits beside the logo files, and the ico holds 16, 20, 24, 32, 40, 48, 64, 128 and 256 pixel images rendered from it.
- [ ] The art spans at least 90 percent of the width of every image.
- [ ] `powershell -ExecutionPolicy Bypass -File scripts/check-exe-resources.ps1` passes.

## Notes

Source `logos/toastdeck/variant-03-pinned-solid-dark.svg`; art box x 104 to 408, y 112 to 400.
Build with `node scripts/make-ico.mjs`. The same change improves the owner's `logo-design` skill,
which lives outside the repository, as the owner asked.
