# ToastDeck

Windows shows a toast notification for a few seconds and then it is gone, one at a time. If you were away from your PC, you cannot tell what happened. ToastDeck keeps your notifications on screen as a stack of cards until you dismiss them, so you come back to everything you missed.

- Cards stay until you dismiss them, or for a time you choose.
- Light and dark themes, a screen corner of your choice and a chime from 48 Android notification tones.
- A tray icon for everything else. No account, and no network code.

Built and tried on Windows 11; Windows 10 is untested.

## Download

1. Open [the latest release](https://github.com/nakorncode/toastdeck/releases/latest).
2. Under `Assets`, download `toastdeck-setup-<version>.exe`.

To check the download, run this PowerShell command in the folder that holds the file, and compare the result with the contents of the `.sha256` file of the same release:

```powershell
Get-FileHash .\toastdeck-setup-<version>.exe -Algorithm SHA256
```

## Install

Run the downloaded file. It asks no questions: it installs ToastDeck for your account to `%LOCALAPPDATA%\Programs\toastdeck`, adds a Start menu entry and starts it. No administrator rights are needed.

The setup file is not code-signed, so Windows SmartScreen may warn about an unknown publisher. To run it anyway, choose `More info`, then `Run anyway`.

To build the setup file from the source instead, see [CONTRIBUTING.md](CONTRIBUTING.md).

## First run

ToastDeck has no main window. It puts an icon in the notification area (Windows may keep it behind the arrow next to the clock) and waits for notifications.

It needs permission to read your notifications. When the permission is off, a card says so: turn on notification access in Windows Settings under Privacy & security, then choose `Retry notification access` in the tray menu.

To start it with Windows, open the tray menu and choose `Settings`, then `Start with Windows`.

## Using the cards

- A new notification appears as a card within about two seconds.
- Click the close button of a card to dismiss it.
- Click the card itself to dismiss it and open the app that sent it. When Windows does not say which app that is, the card is only dismissed.
- Click `Clear all` above the cards to dismiss them all, except the notice that notification access is off, which has its own close button. The header also shows how many cards there are.
- When the cards do not fit on the screen, the newest are shown and the others come into view as you dismiss.

What ToastDeck does not do:

- The Windows banner still appears next to the card. [Why there is no setting to hide it](docs/decisions/20261207-1327-no-setting-to-hide-the-windows-banner.md).
- Dismissing a card does not remove the notification from the Windows notification list, and clearing it there does not remove the card.
- Notifications that arrived before ToastDeck started are not shown.
- Cards are not kept across a restart, and at most 50 are held; the oldest go first.
- Cards appear on the primary monitor.

## Tray menu

- `Retry notification access` asks Windows for notification access again. It is greyed out while access is allowed.
- `Clear all` removes every card except the notification access notice.
- `Send test notification` sends a real Windows notification, so you can see it arrive as a card.
- `Settings` opens the choices below.
- `About` shows the version, where the sounds come from and the licence.
- `Quit` ends ToastDeck and removes the icon.

Only one copy runs at a time; starting ToastDeck while it is already running does nothing.

## Settings

Each choice takes effect at once and is saved at once.

| Setting | What it does | Default |
|---|---|---|
| `Start with Windows` | Starts ToastDeck when you sign in | Off |
| `High priority` | Raises the priority of the ToastDeck process. Available while `Start with Windows` is on | Off |
| `Play sound` | Plays a chime when a new card arrives | On |
| `Sound tone` | Chooses the chime from 48 Android notification tones. Rest the pointer on one to hear it; click to choose it | Argon |
| `Card duration` | 10 seconds, 30 seconds, 1 minute, 5 minutes, or until dismissed | Until dismissed |
| `Screen corner` | Where the cards stack | Bottom right |
| `Theme` | `System` follows the Windows app theme; `Light` and `Dark` stay as chosen | System |

## What is stored on your PC

Notification text is held in memory only, while its card exists. In `%APPDATA%\toastdeck`:

- `settings.txt` holds your settings.
- `toastdeck.log` records starts, stops, notification access changes and errors, never notification content: no app names, titles or bodies. It stays under 64 KiB, with one older copy in `toastdeck.log.1`.

`Start with Windows` writes the `toastdeck` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, and turning it off removes that value.

## When something is wrong

| What you see | What to try |
|---|---|
| Not sure it works | Choose `Send test notification`: a card should appear within about two seconds |
| No card for a notification | Choose `Retry notification access`; if it is greyed out, quit ToastDeck and start it again, which clears the cards. Check that the app's notifications are turned on in Windows: an app that draws its own pop-up sends no Windows notification for ToastDeck to read |
| No chime | Check `Play sound`, the output volume and the volume of ToastDeck in the Windows volume mixer |
| It does not start at sign-in | Turn `Start with Windows` off and on again, and check the startup apps list in Task Manager |
| No tray icon | Look behind the arrow next to the clock; otherwise start ToastDeck from the Start menu |
| Anything else | Read `toastdeck.log` and attach it to your report |

## Update and remove

- **Update:** run the newer setup file. It closes the running ToastDeck first.
- **Remove:** use the list of installed apps in Windows Settings. This removes the program, the Start menu entry and the start-with-Windows entry. Your settings and log in `%APPDATA%\toastdeck` are kept; delete that folder to remove them too.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for building, checks, the layout of the code and releases. [The roadmap](docs/ROADMAP.md) lists what may come next.

## License

MIT, see [LICENSE](LICENSE).

The chimes are notification tones from the Android Open Source Project, licensed under the Apache License 2.0 and embedded in the program. See [the notice](assets/sounds/wav/NOTICE.md) and [the licence text](assets/sounds/aosp/LICENSE-APACHE-2.0.txt).
