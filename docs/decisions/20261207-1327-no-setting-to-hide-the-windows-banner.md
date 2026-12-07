---
id: 20261207-1327-no-setting-to-hide-the-windows-banner
status: in-force
superseded_by: none
created: 2026-12-07T13:27:45+07:00
work_item: 20261207-1326-native-banner-investigation
---

# toastdeck offers no setting that hides the Windows toast banner

## Decision

toastdeck shows its cards next to the Windows banner. It has no setting that hides the banner, and
it writes no Windows notification setting, for itself or for any other app.

## Why

No documented way was found for an app to hide the banners of other apps while it still receives
their notifications. The evidence is in
`docs/research/20261207-1328-hiding-the-windows-toast-banner.md`.

Rejected:

- Setting `ShowBanner` to 0 for every app: no documentation found, untested, and the values would
  stay changed after a crash or an uninstall that did not restore them.
- `ToastEnabled` set to 0: an earlier test outside this repository, not repeated here, found that it
  also silences the sending apps, which would leave nothing to show.
- Hiding the banner window from outside: no documentation found and untested; it is expected to
  depend on how one Windows version draws the banner.
- Starting a focus session: it needs an unlock token issued by Microsoft.

## Consequences

Later work must not write under the Windows notification registry keys without replacing this
decision. A new record is due when Microsoft documents a way, or when a test on an agreed machine
shows that a per-app route is safe and reversible. A user who wants no banner for an app can turn it
off in the Windows notification settings; whether toastdeck still shows a card for that app is
untested.
