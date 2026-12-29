# TODO

## Manual test

The user did these tests on 2026-12-01 with a real WhatsApp login.

- [x] Sign in with the QR code. The login survives a restart.
- [x] A real toast appears with the name "WhatsApp" while the window is hidden in the tray.
- [x] A click on the toast shows the window and opens the chat. This covers the `src/notify.js` edit that came after the review.
- [x] The tray menu item "Quit" stops the app.
- [x] The tooltip shows the unread count.
- [x] An external link opens in the default browser.
- [ ] Test the tray left click and the menu item "Show WhatsApp". The user did not report on these.
- [x] Start test of the release executable (2026-12-01): the window title, the WebView2 profile folder, and the registry entry are correct.

## Known limits

The adversarial review found these limits.

- [ ] Runtime errors after startup (toast failure, browser open failure) go only to stderr. A release build does not show stderr. A log file is a possible fix.
- [ ] A click on a toast in the Action Center can do nothing after the toast left the screen. The app has no COM activator. Not tested.
- [ ] `about:blank` and `blob:` new-window requests are denied with no fallback, for example a PDF in a blob tab. Not tested.
- [ ] Low, not proven: a second start with no foreground right (Task Scheduler, a background launcher) shows the first window, but it can stay behind the active app and only flash in the taskbar.
- [ ] Low, not proven: a second start in the few milliseconds after "Quit" can exit with code 0 while the first instance also exits. Then no app runs.
- [ ] Note: an instance of a build older than the single-instance guard has no mutex. A new build next to it is a separate instance until the old process stops. This is a one-time effect.

## Open tests

Toast tag and `close()` (branch `feat/toast-tag`). No run test was possible, because the app of the user was in operation.

- [x] A toast still appears with the name "WhatsApp". The user confirmed this on 2026-12-01 with the release build.
- [x] A click on the toast still shows the window and opens the chat. Confirmed.
- [x] Two messages in one chat give one toast, not two. Confirmed.
- [x] A toast goes away when the chat is read in the app. Confirmed, so WhatsApp Web calls `close()`.
- [x] WhatsApp Web uses one tag for each chat. The one-toast result shows this.
- [x] Windows accepts the 16-character toast key and the group name on the Windows build of the user. The toast result shows this.

- [x] Two-instance run test with the release build (2026-12-01): the second start exited with code 0 in 54 ms. The hidden window of the first instance came to the foreground. One process stayed.

Downloads (branch `feat/downloads`).

- [x] The `Save As` dialog appears with a real login, and a file saves to the Desktop. The user confirmed this on 2026-12-29.
- [ ] Not reported yet: change the name, cancel, save over an existing file and confirm the prompt, and a second download after a cancel.
- [ ] For a dot-file such as `.env`, the dialog uses the text after the dot as the extension and the filter.
- [ ] Unverified: the code does not initialize COM itself and depends on the COM state of the UI thread. If COM is not available, the app refuses the download with one stderr line.
- [ ] Unverified: the behaviour of a tray "Quit" or a second download click while the dialog is open.
- [ ] The navigation rule now also permits a top-level navigation to a WhatsApp blob. If such a blob opens in the main frame (image, PDF, HTML), the window leaves the chat UI and has no back control. Not verified.
- [ ] Low: the reserved-name list leaves out `COM0`, `LPT0` and the superscript forms (`COM¹`-`COM³`, `LPT¹`-`LPT³`).
- [ ] Low: the length limit counts Unicode characters, but NTFS limits a name to 255 UTF-16 units. A long name of characters outside the BMP (for example emoji) can still fail.
- [ ] A failed download after the dialog shows no message to the user. In the release build, stderr is not visible.

Rebrand to WrappApp (branch `feat/wrappapp-rebrand`). The user tested the release build by hand on 2026-12-29. All passed.

- [x] The icon is correct in the title bar, the taskbar and the tray.
- [x] The login stays valid, with no new QR code.
- [x] A toast shows the name "WrappApp". Windows can keep the old name in its cache for some time.
- [x] A second start of `wrappapp.exe` shows the first window.
- [ ] Low: the icons load at the system DPI at start. On a monitor with a different scale, Windows scales them.

Low memory level while the window is hidden. The user tested this with a real login on 2026-12-29.

- [x] After a long scroll, the hidden app uses 291 MB of private memory. Before the change, it used 841 MB.
- [x] A toast arrives while the window is hidden.
- [x] A click on that toast shows the window and opens the chat.
- [ ] The hidden memory increased slowly in a test of 5 minutes, from 274 MB to 309 MB. It is not known where this stops.
- [ ] Idea: also tell the page that it is hidden (`set_visible(false)` on the webview). This can reduce the CPU use (about 3% of one core) and the memory. Not tested. Check the toasts again after it.

Start with Windows (branch `feat/autostart`). The registry functions and the hidden start passed a test with an isolated copy on 2026-12-29.

- [x] After a restart of Windows, the app starts by itself, a toast arrives, and a click on it opens the message. The user confirmed this on 2026-12-29.
- [x] A click on the menu item switches autostart on and off. The user confirmed this on 2026-12-29.
- [ ] Not tested: at a Windows login, the active app keeps the keyboard focus.
- [ ] Test a hidden start with no network. If the page does not load again when the network returns, no messages arrive.
- [ ] Low, not proven: if Explorer is too busy at login, Windows can refuse the tray icon, and `tray-icon` ignores the error. A normal second start shows the window.
- [ ] Low, not proven: the check mark shows "off" if the app starts through a different spelling of its path. One click corrects it.
- [ ] The check mark does not change while the app runs if the user changes the switch in Task Manager.
- [ ] Make the README image `docs/images/tray-menu.png` again. It does not show "Start with Windows".

## Deploy and ops

- Replace each old shortcut and taskbar pin with one to `wrappapp.exe`. An old shortcut can start an old build. A build from before the single-instance guard opens a second window.
- A start of an old `whatsapp-tray.exe` sets the toast name back to "WhatsApp" until WrappApp starts again.

- No SQL, env var, or migration step. Build the new executable and replace the old one. Stop the old process first (see the note above). This is valid for the toast tag change and the download change too.

## Not built

These items need a decision by the user.

- [x] Exe icon resource. Done in the rebrand to WrappApp.
- [x] Autostart with Windows. Built on 2026-12-29.
- [ ] Installer.
- [x] Start minimized to the tray. The argument `--hidden` does this.
- [x] Run `git init` for the folder. The user did this on 2026-12-01. The branch is `main`.
