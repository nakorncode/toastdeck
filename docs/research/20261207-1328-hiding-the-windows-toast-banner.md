---
id: 20261207-1328-hiding-the-windows-toast-banner
created: 2026-12-07T13:28:00+07:00
work_item: 20261207-1326-native-banner-investigation
status: current
superseded_by: none
---

# Can toastdeck hide the Windows toast banner safely?

## Question

Can a per-user, unpackaged desktop program hide the toast banners of other apps while it still
receives their notifications? The decision waiting on it: whether toastdeck offers a setting that
hides the Windows banner.

## Answer

No documented way was found. The listener API reads and removes notifications and has no banner
control, and `SuppressPopup` belongs to the app that sends the toast. Starting a focus session needs
an unlock token from Microsoft. For registry values and hiding the banner window, no documentation
was found, and neither has been shown here to hide banners while the listener keeps receiving.

## Findings

| Finding | State | Source |
|---|---|---|
| The documented listener members read, remove and report notifications; none hides or intercepts a banner | verified | https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.management.usernotificationlistener and https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener |
| `ToastNotification.SuppressPopup` is set by the app on a toast that it sends itself | verified | https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.suppresspopup |
| An unpackaged program can list notifications on Windows 11 build 26300 | verified | `docs/work/20261207-1139-toast-capture/evidence/e2e-capture.txt`, a recorded pass of `scripts/e2e-capture.ps1`; the build number is that of the machine, read with `ver` |
| Reading the focus state is open to apps; starting or ending a focus session needs an unlock token from Microsoft | verified | https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager |
| The notification entries of the policy CSP that were read contain none that hides banners | verified | https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-notifications |
| Windows Settings lets the user turn off notification banners for each app | verified | https://support.microsoft.com/windows/feeca47f-0baf-5680-16f0-8801db1a8466 |
| The listener still receives the notifications of an app whose banners the user turned off | unverified | Turning one app's banners off and listing its notifications would settle it |
| The full set of Group Policy templates contains no setting that hides banners only | unverified | Reading every ADMX notification setting would settle it |
| The per-app registry values `ShowBanner`, `Enabled` and `ShowInActionCenter` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings` are undocumented | unverified | No Microsoft page was found; a Microsoft page would settle it |
| `ShowBanner` set to 0 for an app hides its banner and the listener still receives the notification | unverified | A test on a machine whose owner agrees would settle it |
| `NOC_GLOBAL_SETTING_TOASTS_ENABLED` set to 0 hides banners and the listener still receives the notification | unverified | No source found; a test on a machine whose owner agrees would settle it |
| `PushNotifications\ToastEnabled` set to 0 also silences the sending apps | unverified | An earlier test outside this repository; repeating it would settle it |
| Notifications held back by Do Not Disturb still reach the listener | unverified | https://support.microsoft.com/windows/feeca47f-0baf-5680-16f0-8801db1a8466 says they go to Notification Center; turning Do Not Disturb on and listing would settle it |
| Hiding the banner window from outside works and is stable | unverified | No source found; a test on several Windows versions would settle it |

## Sources

- https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener
- https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.management.usernotificationlistener
- https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.suppresspopup
- https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-notifications
- https://support.microsoft.com/windows/feeca47f-0baf-5680-16f0-8801db1a8466
