# WrappApp

Tagline: "Less bloat. More chat." The old name was WhatsApp Tray (`whatsapp-tray`).

Unofficial Windows tray wrapper for WhatsApp Web. No relation to WhatsApp or Meta.

## Stack

- Rust edition 2024, Windows 11 only. Needs WebView2 Runtime and the Visual Studio C++ build tools.
- Crates: tao, wry, tray-icon, windows, open, serde_json, url, winreg, windows-sys. Build dependency: winresource.

## Commands

```powershell
cargo run
cargo build --release
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The project has no unit tests. Run the two checks before each change is final.

## File map

- `src/main.rs`: window, tray, navigation rules, IPC, toasts, registry.
- `src/toast.rs`: the `Toasts` struct. Shows, replaces, and closes toasts through WinRT.
- `src/download.rs`: download handlers. Tests the source, cleans the file name, shows the `Save As` dialog.
- `src/autostart.rs`: the "Start with Windows" registry entry and the `--hidden` argument.
- `src/notify.js`: injected at page start. Replaces `window.Notification`.
- `build.rs`: puts `assets/icon.ico` and the version info in the executable.
- `assets/icon.svg`: source of the icon. `assets/icon.ico`: made from it, 16 to 256 px.
- `.github/workflows/ci.yml`: format, lint and test on `dev`, `main` and pull requests. `release.yml`: a `v*` tag builds and publishes a release.
- `README.md`: user docs. `TODO.md`: open items.

## Rules

- Target Windows only. Do not add cross-platform code.
- Use no WhatsApp logo, WhatsApp green or phone symbol. All icons come from `assets/icon.ico`.
- Keep the old name in the profile folder, the AppUserModelID, the mutex and the event. A change loses the login or lets an old and a new build run together.
- Accept IPC only from the origin `https://web.whatsapp.com`.
- JSON-encode each page-controlled string before it goes into evaluated script.
- Pass only `http` and `https` URLs to `open`.
- Keep the WebView2 profile in `%LOCALAPPDATA%\whatsapp-tray\`.
- Keep the app single-instance through the named mutex and event. Do not find the window by its title.
- Never pass a page tag to Windows directly. Use the hashed toast key.
- Build toast XML through the DOM. Do not format page text into XML.
- Permit a download only from a `blob:` URL with the origin `https://web.whatsapp.com`, or from an `https` WhatsApp host.
- Let the user select the download path in the `Save As` dialog. Do not save a download with no dialog.
- Never use a page file name before `safe_file_name` cleans it.
- Replace an existing file only through the overwrite prompt of the dialog.

## Session note: 2026-12-01

- Built the app `whatsapp-tray`: window, tray, toasts through injected script, unread count in the tooltip, navigation rules.
- An adversarial review passed after one fix round. The checks and a 10-second start test pass.
- After the review, one low finding was fixed in `src/notify.js`: a toast click dispatches `click`, then calls `close()`. The refuter did not see this edit.
- The release build passes. The release executable started with the window title "WhatsApp", the WebView2 profile folder, and the registry entry for the toast name.
- The user tested by hand with a real login: QR login, restart, toast, toast click, tooltip count, external link. All passed.
- The user ran `git init`. The user chose `main` for the first commits. There is no `dev` branch.
- Open items and known limits are in `TODO.md`.

## Session note: 2026-12-01 (single instance)

- Built a single-instance guard in `src/main.rs`: the mutex `Local\WhatsAppTray.App.Instance` and the auto-reset event `Local\WhatsAppTray.App.Show`. A second start signals the event and exits with code 0. If the first instance does not answer in about 1 second, a message box shows and the exit code is 1. `Cargo.toml` has more `windows-sys` features and no new crate.
- The review failed the first version on one medium finding: a failure of the best-effort call `AllowSetForegroundWindow` stopped the signal. The builder fixed it and the recheck passed. The checks and `cargo build` pass.
- The two-instance run test passed with the release build: the second start exited with code 0, and the hidden first window came to the foreground.
- Branch: `feat/single-instance`.

## Session note: 2026-12-01 (toast tag)

- Built `src/toast.rs`: toasts honour the notification `tag` and `close()`. A new toast with the same non-empty tag replaces the earlier one. The crate `tauri-winrt-notification` is replaced by `windows` 0.62.2.
- The review failed the first version on one medium finding (`close()` of an older notification removed the newer toast) and 3 low findings. The builder fixed all 4 and the recheck passed. The checks and `cargo build` pass.
- The user tested the release build by hand: toast, toast click, one toast for each chat, and toast removal when the chat is read. All passed.
- WhatsApp Web uses one notification tag for each chat and calls `close()` when the chat is read.
- Branch: `feat/toast-tag`.

## Session note: 2026-12-01 (downloads)

- Built `src/download.rs`: file download support. Before, a click on the download control did nothing, because the navigation rules cancelled the `blob:` URL. Now `open_if_external` permits a `blob:` URL with the origin `https://web.whatsapp.com`, and the webview has a download-started handler and a download-completed handler. `Cargo.toml`: the `windows` crate has more features (`Win32_System_Com`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_Foundation`). No new crate.
- First version: automatic save in the Downloads folder with a ` (1)` suffix. The review failed it on one medium finding (a file name with `:` addressed an alternate data stream of an existing file) and 4 low findings. The builder fixed all 5 and the recheck passed.
- The user tested it with a real login and saw nothing happen. A run with temporary log lines (now removed) showed that the files were in the Downloads folder, but the app gave no sign. The log also showed that WhatsApp Web clicks an anchor with a `blob:` URL, the handler gets that URL, and WebView2 honours the path that the handler sets.
- The user asked for a dialog. Second version: the app shows the `Save As` dialog (`IFileSaveDialog`), owned by the main window, for a permitted download. The dialog has the cleaned name, starts in the Downloads folder, then keeps the last folder. A cancel refuses the download. The app adds no ` (1)` suffix, and the dialog asks before it replaces a file. A dialog error or a failed download writes one line to stderr.
- The review passed with 3 low findings. The orchestrator fixed one after the review: a failure of `SetDefaultFolder` no longer stops the download. The refuter did not see this edit. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo build --release` pass.
- The user confirmed on 2026-12-29 that the dialog appears and that a file saves to the Desktop. The other dialog cases are open in `TODO.md`. Branch: `feat/downloads`.

## Session note: 2026-12-29 (WrappApp rebrand)

- The user saw two instances. The cause was not the code: an old build from before the single-instance guard was in operation, from a path in `target\release\build`.
- The user chose the name WrappApp and the tagline "Messaging, all wrapped up.", then changed the tagline to "Less bloat. More chat.". "WhatsApp" is a trademark. A medical app has the name "WrapApp", with one "p".
- The icon came from Higgsfield (GPT Image 2.6, SVG output, 2 credits): a speech bubble with a ribbon that forms a "W".
- The package and the executable are now `wrappapp`. New: `build.rs`, `assets/`, and the build dependency `winresource`. The icon that the code generated is gone.
- The review passed with no code defect. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo build --release` pass. The user tested the release build by hand: login, icons, toast name and second start. All passed.
- Branch: `feat/wrappapp-rebrand`.

## Session note: 2026-12-29 (memory)

- Compared the private memory of the full process tree with WhatsApp Desktop, which also uses WebView2. The page needs the same memory in both apps (about 540 MB after a long scroll). The results are in `README.md`.
- WrappApp kept 841 MB while it was hidden. `set_memory_level` in `src/main.rs` now sets the WebView2 memory level to low on hide and to normal on show. The hidden value is now 291 MB. WhatsApp Desktop uses 161 MB.
- Do not suspend the page (`TrySuspend`): the page receives the messages, so a suspended page gives no toasts. WhatsApp Desktop can do it because Windows starts it for push messages.
- The user tested the new build by hand: a toast arrived while the window was hidden, and the click opened the correct chat.
- Branch: `dev`.

## Session note: 2026-12-29 (autostart)

- Built `src/autostart.rs` and the tray check item "Start with Windows", off by default. It writes the `Run` value `WrappApp` with the argument `--hidden`, which starts the app with no window and the low memory level.
- Task Manager keeps its own switch in `StartupApproved\Run`. The check mark reads both keys, and a switch to on deletes the disabled flag.
- A second start with `--hidden` exits with code 0 and does not show the first window.
- The review passed with 3 minor findings. The orchestrator fixed one after the review: `with_focused(false)` for a hidden start. The refuter did not see this edit. The other two are in `TODO.md`.
- The user tested it by hand with a real login: after a restart of Windows, the app started by itself, a toast arrived, and the click opened the message.
- Branch: `feat/autostart`.
