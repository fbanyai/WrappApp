<img src="assets/icon.svg" alt="WrappApp icon" width="96">

# WrappApp

**Less bloat. More chat.**

[![CI](https://github.com/fbanyai/WrappApp/actions/workflows/ci.yml/badge.svg)](https://github.com/fbanyai/WrappApp/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/fbanyai/WrappApp)](https://github.com/fbanyai/WrappApp/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

A small Rust app for Windows 11 that shows WhatsApp Web in its own window, hides to the system tray, and shows native toasts for new messages.

This is an unofficial wrapper. It has no relation to WhatsApp or Meta.

[Download the latest release](https://github.com/fbanyai/WrappApp/releases/latest) or [build it from the source](#build-from-the-source).

<p align="center">
  <img src="docs/images/login-window.png" alt="WrappApp window with the WhatsApp Web login page and a blurred QR code" width="800">
</p>
<p align="center"><em>Scan the QR code one time. After that, your chats have their own window, away from your browser tabs.</em></p>

## Rationale

In November 2025, [Meta replaced the native WhatsApp app for Windows](https://www.windowslatest.com/2025/11/12/meta-just-killed-native-whatsapp-on-windows-11-now-it-opens-webview-uses-1gb-ram-all-the-time/) with a wrapper that loads WhatsApp Web in WebView2. If the desktop app is a web wrapper, the wrapper can be small, open and simple. WrappApp is that wrapper.

A browser tab also shows WhatsApp Web, but it is easy to close by accident, and it has no tray icon. WrappApp gives the page the parts of a desktop app, and little else:

- **It stays available.** The close button hides the window, and messages continue to arrive.
- **It behaves like a Windows app.** It has a tray icon with the unread count, native toasts, a "Save As" dialog and one single instance.
- **It stays small.** The app is one executable of about 1.6 MB. It uses the WebView2 Runtime that Windows 11 already has, and does not include its own browser.
- **It is easy to examine.** The source is a few short files. The page can send only notification messages to the app, and links to other sites open in your browser.

### What WrappApp does not do

- **It does not make WhatsApp Web lighter.** The page runs in WebView2, as in the official app, and needs the same memory in both. See [Memory use](#memory-use).
- **It does not notify you after you quit it.** The app must stay in the tray. Windows can start the official app again for a new message.
- **It does not change WhatsApp.** It adds no features to the chats, and it does not remove limits of WhatsApp Web.
- **It does not update itself.** Download a new release to get a new version.

### Memory use

WrappApp is much smaller than the official app, but only a little lighter with the window open. In the background, the official app uses less memory.

| Private memory                      | WrappApp | WhatsApp Desktop |
| ----------------------------------- | -------- | ---------------- |
| Window open, after the start        | 594 MB   | 629 MB           |
| Window open, after a long scroll    | 865 MB   | 930 MB           |
| Hidden, after the same scroll       | 291 MB   | 161 MB           |
| The app process, without WebView2   | 3 MB     | 118 MB           |

| Size          | WrappApp | WhatsApp Desktop |
| ------------- | -------- | ---------------- |
| Download      | 0.7 MB   | 133 MB           |
| Installed app | 1.5 MB   | 307 MB           |

These are median values of the full process tree, from one computer with one account, on 2026-12-29. The versions are WhatsApp Desktop 2.2649.103.0 and WebView2 159. The start values of two WrappApp runs differed by 5%, so the differences with the window open are small. Your values depend on your chats.

## Features

- The close button hides the window to the system tray. The app continues to run and to receive messages.
- Native Windows toasts show new messages. A click on a toast opens the chat.
- A new message in a chat replaces the earlier toast of that chat, when WhatsApp Web gives both the same tag.
- The tray tooltip shows the unread count, for example "WrappApp - 3 unread".
- The app releases memory while its window is hidden.
- The app can start with Windows, directly in the tray and with no window. This is off by default.
- The login survives a restart. You scan the QR code only one time.
- Links to other sites open in your default browser.
- A second start shows the window of the app that already runs.
- A download from WhatsApp Web (for example a PDF) shows the Windows "Save As" dialog. The dialog has the file name filled in. You select the folder and the name. If the file exists, the dialog asks before it replaces the file.
- A cancel in the dialog cancels the download. The app refuses a download that does not come from WhatsApp.
- The release executable is one file of about 1.6 MB. It opens no console window.

## Installation

WrappApp needs Windows 11 and the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which Windows 11 includes. There is no installer.

1. Download the zip file from the [latest release](https://github.com/fbanyai/WrappApp/releases/latest).
2. Extract `wrappapp.exe` to a folder of your choice. It needs no other files.

The executable has no digital signature, so Windows SmartScreen can show a warning at the first start. If you prefer not to run it, build it from the source.

### Build from the source

You need these tools:

- [Rust](https://rustup.rs/) 1.92 or later.
- The Visual Studio C++ build tools (the "Desktop development with C++" workload).

Then build the release executable:

```powershell
git clone https://github.com/fbanyai/WrappApp.git
cd WrappApp
cargo build --release
```

The executable is `target\release\wrappapp.exe`.

## Quick start

1. Run `wrappapp.exe`. A window with the title "WrappApp" shows a QR code.
2. Open WhatsApp on your phone and scan the QR code. Your chats appear.
3. Click the close button. The window goes away and the WrappApp icon stays in the system tray.
4. Left-click the tray icon to show the window again.

## Usage

| Action                            | Result                                                  |
| --------------------------------- | ------------------------------------------------------- |
| Click the close button            | The window hides to the tray. The app continues to run. |
| Left-click the tray icon          | The window shows and gets the focus.                    |
| Right-click the tray icon         | The menu opens: "Show WrappApp", "Start with Windows" and "Quit". |
| Select "Start with Windows"       | A check mark shows, and the app starts in the tray at each login. Select it again to switch it off. |
| Select "Quit"                     | The app stops. This is the only way to stop it.         |
| Click a toast                     | The window shows and the chat opens.                    |
| Hold the pointer on the tray icon | The tooltip shows the unread count.                     |
| Click a link to a different site  | The link opens in your default browser.                 |
| Start the app a second time       | The window of the first instance shows.                 |

Bring your chats back, start the app with Windows, or stop it, from the tray:

![Tray menu with the items "Show WrappApp", "Start with Windows" with a check mark, and "Quit"](docs/images/tray-menu.png)

### Start with Windows

"Start with Windows" writes the value `WrappApp` to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. The value contains the path of the executable and the argument `--hidden`, which starts the app with no window.

- If you move `wrappapp.exe`, select the item again. The entry contains the old path until then.
- You can also switch the entry off in Task Manager or in Settings > Apps > Startup. The check mark shows that change after the next start of the app.
- Before you delete the app, switch the item off.

### Sign out or reset

The app keeps its WebView2 profile (the login, the cache, the cookies) in `%LOCALAPPDATA%\whatsapp-tray\`. The folder keeps the old name of the app, so that the login stays valid.

1. Select "Quit" in the tray menu.
2. Delete the folder `%LOCALAPPDATA%\whatsapp-tray\`.
3. Start the app again. It shows a new QR code.

## How it works

```mermaid
graph LR
    A[WhatsApp Web page] -->|new Notification| B[src/notify.js]
    B -->|wry IPC| C[src/main.rs]
    C --> D[Windows toast]
    D -->|click| C
    C -->|show window, call onclick| A
```

- `src/main.rs` creates the window (`tao`), the WebView2 view (`wry`), and the tray icon (`tray-icon`).
- `src/autostart.rs` reads and writes the registry entry for "Start with Windows".
- `src/notify.js` runs at page start. It replaces `window.Notification` and sends each notification to Rust over wry IPC.
- Rust accepts IPC only from the origin `https://web.whatsapp.com`.
- `src/toast.rs` shows the toast through direct WinRT calls with the `windows` crate. A click on the toast calls the `onclick` of the page notification.
- The toast key is 16 hex characters from a hash of the page tag. If the tag is empty, the key comes from the nonce and the id. Windows limits the tag length, so the page tag never goes to Windows directly.
- A new notification with the same non-empty tag replaces the earlier toast, on the screen and in the Action Center. Notifications with no tag stack.
- `notification.close()` removes the toast. A close from a notification that does not own the toast does nothing.
- The title is cut at 200 characters and the body at 1000 characters. Rust builds the toast XML through the DOM, so the page cannot add markup.
- Each page load has a nonce, so an old toast cannot click a new notification.
- At start, the app registers the AppUserModelID `WhatsAppTray.App` under `HKCU\Software\Classes\AppUserModelId\`. This gives the toast the name "WrappApp".
- The app reads the unread count from the page title, for example `(3) WhatsApp`.
- At start, the app creates the named mutex `Local\WhatsAppTray.App.Instance`. If the mutex exists, the app is a second instance.
- The first instance creates the named event `Local\WhatsAppTray.App.Show`. A second start signals this event and exits. The first instance then shows its window. A second start with `--hidden` exits and sends no signal.
- The AppUserModelID, the mutex and the event keep the old name of the app. Thus, an old build and a new build cannot run at the same time.
- `build.rs` puts `assets/icon.ico` in the executable. The window, the taskbar and the tray load the icon from there. `assets/icon.svg` is the source image.

### Navigation rules

| Request                                                              | Result                        |
| -------------------------------------------------------------------- | ----------------------------- |
| Navigation to `web.whatsapp.com`, `*.whatsapp.com`, `*.whatsapp.net` | Stays in the window.          |
| Navigation to a different `http` or `https` host                     | Opens in the default browser. |
| A link that asks for a new window (`http` or `https`, each host)     | Opens in the default browser. |
| A `blob:` URL with the origin `https://web.whatsapp.com`             | Permitted, for downloads.     |
| Other schemes (`file:`, `javascript:`, `blob:` in a new window)      | Blocked.                      |

## Development

Run a debug build:

```powershell
cargo run
```

Run these checks before a change is final:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The project has no unit tests. It targets Windows only.

GitHub Actions runs the checks on each push to `dev` or `main` and on each pull request. To make a release, set the version in `Cargo.toml` and push a tag with the same version:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

The workflow builds the app and publishes a zip file with `wrappapp.exe` on the GitHub releases page.

## Troubleshooting

| Problem                                                   | Cause and solution                                                                                                               |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `cargo` is not found                                      | The terminal is older than the Rust installation. Open a new terminal.                                                           |
| A message box shows an error at start, then the app exits | `LOCALAPPDATA` is not set, the registry write failed, or WebView2 Runtime is not installed. Read the text in the message box.    |
| No toast appears                                          | Check that Windows notifications are on for "WrappApp" in Settings > System > Notifications. Check that "Do not disturb" is off. |
| "WrappApp is already running but does not respond"        | The first instance hangs or is in an error state. Stop `wrappapp.exe` in Task Manager, then start the app again.                 |
| The page asks for the QR code again                       | The phone removed the linked device, or the profile folder was deleted. Scan the QR code again.                                  |

## Limits

The main flows passed a manual test with a real WhatsApp login on 2026-12-01. A download through the "Save As" dialog passed a manual test on 2026-12-29. The known limits and the open items are in [TODO.md](TODO.md).

## Disclaimer

This project is not affiliated with, endorsed by, or connected to WhatsApp or Meta. WhatsApp is a trademark of its owner.

## License

[MIT](LICENSE)
