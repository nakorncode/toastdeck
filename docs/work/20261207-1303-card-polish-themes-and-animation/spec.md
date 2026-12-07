---
id: 20261207-1303-card-polish-themes-and-animation
status: active
created: 2026-12-07T13:03:00+07:00
kind: feature
---

# Refined cards: light and dark themes, a readable header, spacing and a subtle appear animation

## Problem

The cards work but look plain: one dark style whatever the Windows theme, no depth, a header text that disappears on a busy screen, and cards that pop into place. The owner asked for a user interface like the earlier one but prettier.

Size: full spec, four tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The theme follows the Windows app theme by default; `Settings`, `Theme` offers System, Light and Dark (ids 1400 to 1402) and the choice is saved | Following the system is what users expect; the override is cheap | assistant |
| D2 | Colours live in one pure `theme` module as two palettes; text on cards, header and buttons keeps a contrast ratio of at least 4.5 to 1, checked by a unit test | A look that cannot be read is not polish, and contrast is measurable | assistant |
| D3 | The look: a rounded card (radius 12) with a thin border and a soft drop shadow, a 3 DIP accent bar in the brand indigo on the left edge, a header drawn on its own rounded backdrop, and a little more air between lines | A readable header on any screen and a family resemblance with the logo | proposed: visual taste is the owner's; this is one restrained option |
| D4 | A new card fades in and slides 16 DIPs from the screen edge of its corner over 180 milliseconds with an ease-out curve; nothing else moves | Subtle, and it tells the eye which card is new | assistant |
| D5 | When Windows animation effects are off (`SPI_GETCLIENTAREAANIMATION`), cards appear at once | Respect the accessibility setting | assistant |
| D6 | The animation runs on a short frame timer that stops when no card is animating | An idle app must use no processor time | the owner asked for a light app |
| D7 | The theme is read again when Windows sends a setting change, so switching the system theme updates the cards | No restart for a theme change | assistant |

Withdrawn: acrylic or mica blur (needs more window machinery and a different render path); a theme file; per-app colours or icons on cards.

## Acceptance

- [ ] `cargo test --locked --lib` passes, with unit tests for the palettes (contrast), theme resolution, the setting, the menu, the easing and the animation state
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `scripts/e2e-overlay.ps1 -Theme light` and `-Theme dark` pass and save screenshots, which the lead looks at and describes in the task notes
- [ ] With no new card, no frame timer is running (checked by a test of the animation state)

## Out of scope

- Blur materials, app icons on cards, multiple monitors, a settings window
- Exit animations and animated reflow of the remaining cards

## Technical shape

`theme` holds `ThemeChoice`, `Palette`, `resolve` and the reading of the Windows app theme. `settings` and `tray::menu` gain the choice. `overlay::window` draws with a palette it is given and with the new look. `anim` holds the pure easing and the appear state keyed by card id; the overlay asks it for each card's offset and opacity and runs a frame timer while it has work. `app` resolves the theme and gives it to the overlay.

Tasks run one after another: 01 theme module and setting, 02 card look, 03 appear animation, 04 wiring and screenshots.

## Risks and unverified facts

- Shadows drawn as stacked translucent rounded rectangles may look banded at high DPI; the screenshots settle it.
- Only the lead's look at screenshots checks the appearance; the owner has the last word.
- Idle processor use found during this item came from capture polling (Windows sends no change event to an unpackaged program): 844 ms per 20 s of a release build at 500 ms polling, 359 ms at 1.5 s. The interval was raised to 1.5 s; D6 is about the animation timer, which stops.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
