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

Microsoft documents no way for an app to hide the banners of other apps while it still receives their
notifications. The evidence is in
`docs/research/20261207-1328-hiding-the-windows-toast-banner.md`.

Rejected:

- Setting `ShowBanner` to 0 for every app: undocumented, untested, and the values would stay changed
  after a crash or an uninstall that did not restore them.
- `ToastEnabled` set to 0: it also silences the sending apps, so there is nothing left to show.
- Hiding the banner window from outside: undocumented and tied to the shell of one Windows version.
- Starting a focus session: it needs an unlock token issued by Microsoft.

## Consequences

Later work must not write under the Windows notification registry keys without replacing this
decision. A new record is due when Microsoft documents a way, or when a test on an agreed machine
shows that a per-app route is safe and reversible. A user who wants no banner for an app can turn it
off in the Windows notification settings.
