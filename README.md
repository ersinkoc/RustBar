# RustBar

RustBar is a floating Windows 11 dock and desktop dashboard built with Rust, GPUI and Win32. It runs alongside Explorer by default. An optional taskbar mode occupies the existing primary Windows taskbar area for the current session. No service or startup changes are required.

## Run

Extract the portable archive and open `rustbar.exe`. Select **RustBar** on the dock to expand the dashboard. Use **Quit** at the bottom of the navigation rail to exit. The tray icon toggles the dashboard on left-click and opens **Customize** on right-click.

```powershell
.\rustbar.exe --panel
.\rustbar.exe --standalone --tray
.\rustbar.exe --bridge
.\rustbar.exe --metro --panel
.\rustbar.exe --bridge --tray
.\rustbar.exe --coast --panel
.\rustbar.exe --boards
.\rustbar.exe --taskbar
.\rustbar.exe --restore
.\rustbar.exe --top
.\rustbar.exe --bottom
```

The position flags override the saved edge at launch. Combine one with `--panel` to open the dashboard immediately.

## Home and launcher

Home shows local time, quick actions, live CPU history, the current focus session and your checklist. Start typing on Home to search. Press Enter to open the first result.

| Input | Effect |
| --- | --- |
| App name | Find installed Start menu shortcuts |
| @editor | Search running windows by title or executable |
| #report | Search file shelf paths |
| / | List dashboard commands including /git, /terminal and /studio |
| =(30+12)*2 | Calculate locally. Enter copies the answer. |

## Shelf, developer tools and terminal

- Drop files and folders onto **Shelf** to retain up to 40 references. Clicking a reference uses its Windows default handler. Removing it leaves the original intact.
- **Load history** reads up to 25 text items from Windows clipboard history if available. Clicking a row copies the text. **Hide** clears the list in RustBar. The dashboard clears the list on navigation and close. RustBar does not log or persist clipboard content.
- Drop a folder on **Developer** to choose a project. Refresh reads the current branch, tracked changes and ten recent commits. New terminal sessions start in this directory.
- Start up to four local ConPTY sessions with PowerShell, CMD, Codex or Claude. Agent buttons launch the corresponding installed CLI from PATH. They use its existing account and settings. Opening the dashboard does not send prompts. Use Page Up / Down for scrollback and Ctrl+Shift+V to paste as a single line. The viewport is 94 × 23 cells with plain text output. Closing a session or quitting RustBar ends its process. Collapsing the dock leaves sessions running.
- **Studio** offers Twilight, Aurora, Coast and Metro landscapes, an accent palette, three spacing levels and a custom landscape. Drop a PNG or JPEG up to 12 MiB onto Studio. Use the four scene selectors on Home to change landscapes. New profiles start in Metro. Existing scene choices are preserved. Coast features animated water reflections. The other built-in scenes use a moving night sky. Motion effects are controlled in **Customize**. HTTPS data sources are disabled by default. See [PLUGINS.md](PLUGINS.md).

## Boards

Open the grid icon on the dock or launch with `--boards`. Studio and Monitor are starting layouts. Create up to 12 named boards with six slots each. Use the arrows or Left and Right keys to change pages. Select a board title to rename it. Enter saves and Escape cancels. Deleting a page requires a second click.

- Drag a card by its heading onto another card to exchange their positions. Drag a pinned executable over a different pin to swap their dock order.
- Use the three dots to choose from ten built-in widgets or local data plugins. The [plugin guide](PLUGINS.md) includes the JSON protocol and a live system drive example.
- The Tasks widget stores a shared checklist. Choose Add task, type a title and press Enter. Clicking a task removes it.
- Layout saves one shared snapshot of visible, non-minimized desktop windows. Restore matches open windows by executable path and occurrence, then scales their rectangles to the available work areas. Multiple windows of the same app may change order. Missing apps are skipped. Restore affects real windows across displays.
- A recent activity update takes over the status area for eight seconds. After that the dock prioritizes the focus timer, active playback, the pinned data plugin and CPU usage in that order.

## Optional taskbar mode

Choose **Customize → Use as taskbar** or launch with `--taskbar`. RustBar takes the primary bottom taskbar's existing strip. Secondary Windows taskbars stay in place. The normal floating position is retained. The mode is session-only and requires a visible, supported bottom taskbar with a matching work area. An incompatible configuration leaves the dock floating.

Choose **Restore Windows taskbar** under Customize, switch display or edge, run `rustbar.exe --restore` from the same installation, or quit RustBar to return to the native bar. Explorer stays running under RustBar. If RustBar exits unexpectedly, the native surface is immediately exposed. No replacement shell is installed.

## Independent notification area

The tray provider and the full-width taskbar layout are separate choices. Open **System tray → Independent tray** or use `--standalone --tray`. The control in the panel saves the preference. The command line overrides it for one run. Choose **Automatic tray** or launch with `--bridge` to return to the Windows integration.

- **No existing shell tray at startup.** RustBar creates its own Windows tray host and accepts standard Shell_NotifyIcon registrations. It stores icons, tooltips, visibility, notification versions and callback identifiers in memory. It routes clicks to the owning window and retires dead clients. This mode does not need Explorer, UI Automation or DWM thumbnail crops for tray items.
- **Explorer already running.** The independent provider uses the separate RustBar_TrayHost endpoint. Only direct clients and RustBar itself appear. Existing Explorer registrations cannot migrate automatically. A sample is included in [examples/direct_client.rs](examples/direct_client.rs). While RustBar is running in this mode, run `cargo run --release --example direct_client` from the source checkout or launch `examples\direct_client.exe` from the portable package.
- **Display area.** In independent mode, `--taskbar` places a full-width strip at the bottom of the primary work area. It leaves the system work area unchanged. RustBar does not stop Explorer, modify the Windows shell registry or install a system-wide hook.
- **Compatibility.** The transport uses Windows-specific, undocumented notification packet layouts. The tested paths include add, modify, delete, hide, show, version 4, basic balloon text and callback dispatch. Full legacy shell services, appbar negotiation, every balloon event and icon rectangle queries are outside this implementation. See [TRAY.md](TRAY.md).

The compact control panel includes master volume, mute, power and connectivity information when there are six or fewer items on the page. Volume changes only when you use a control.

## Automatic tray

With Explorer running, **Automatic tray** combines existing Windows controls with direct registrations by default, even while the dashboard is closed. Switching modes retains direct clients. RustBar displays live DWM crops of the primary notification area and any open overflow surface. Windows UI Automation provides the control identities and actions. Open **System tray** from the navigation rail or the dock chevron. Click to invoke, right-click for the context menu and use the pin to prioritize an item. The panel pages through available controls in groups of twelve. Filter by source or pinned status, type to search tooltips and press Escape to clear. Left and Right change pages. A floating dock prioritizes favorites and fills spare slots with live controls, up to five on wide displays. Taskbar mode shows up to 32 entries depending on available width. Pin labels are saved locally.

Explorer retains ownership of its registrations. Providers that do not expose an invoke pattern, closed overflow windows, apps with inaccessible context menus and secondary notification areas can require the native taskbar. Use **Restore Windows taskbar** if needed.

## Desktop workflow

- **Windows** lists five windows per page. Type to filter by title or application. Left and Right change pages. Enter activates the first result on the current page. Escape clears a query or closes the panel.
- **Window management** uses DWM thumbnails. Hover over a window row or a running app icon while Windows is open. Click the preview to switch. Snap left, Fill and Snap right move the selected window to the chosen display. Fill uses the display work area. Clicking the active task minimizes it.
- **Pins** keep up to six desktop executables on the dock. Use the pin beside a window title. Select a pinned icon to switch to an existing window or start the executable. Remove a pin in Customize. Pins store executable paths without launch arguments.
- **Launcher** indexes local Start menu shortcuts for the current user and all users at startup. Type one or more words and press Enter to open the first match. Quick access includes File Explorer, Task Manager and Windows settings.
- **Focus** supports 15, 25 and 50 minute sessions, pause, resume and reset. Changing duration resets the session. The dock shows the countdown while the dashboard is closed.
- **Media** reads the current Windows media session. Cover art, a cover-derived accent, elapsed time, duration, ten-second seeks, previous, play or pause and next depend on the active player. RustBar does not provide audio content.
- **Activity** retains the last 24 media changes, completed focus sessions and relevant errors in memory. An unread event takes priority in the dock status area. Select the status area to read it. Use **Read notifications** to request a Windows notification snapshot. Open the source application with the arrow or dismiss a notification with ×. Windows controls permission. Use **Find replies** for interactive Windows controls.
- **System** shows CPU usage over the last 40 samples and current physical memory usage. Sampling runs roughly once per second.

## Reply from RustBar

1. Open **Activity → Find replies**. RustBar briefly opens Windows Notification Center with Win+N and inspects visible notification cards. This can temporarily move focus. No background scan of messages runs.
2. Use **All**, **WhatsApp** or **Telegram** to filter the results by notification source. Counts show candidates before validation. Select **Reply** on a candidate. RustBar locates that card again, expands it if needed and checks for a writable reply field with an English or Turkish send action. A card listed in Notification Center may not support replies.
3. Review the recipient and text, type or paste a single-line draft up to 1,000 characters, then click **Send**. Escape cancels. Enter never sends. RustBar checks for a unique matching card and an unchanged field before invoking the native action. An existing, different draft is preserved.
4. **Send invoked** means the native control was invoked. Only the source app can confirm network delivery. Check the conversation before retrying.

This workflow uses the visible Windows UI. It is separate from the optional packaged notification listener. Hidden or withdrawn cards, changes to UI Automation labels, different languages, focus restrictions and ambiguous matches can block it. Drafts and notification text are not saved to settings. Leaving the view clears the local list and draft.

## Personalization

Open **Customize** to choose Violet, Lagoon or Ember, switch between Mica, Acrylic and Solid, disable motion, change the display or edge and toggle individual widgets. Display cycles through connected monitors. One dock is active at a time. Windows from every monitor appear in the same list.

English is the default. Turkish is available in **Customize → Language**. Preferences, pins, board definitions, checklist text, project and wallpaper paths, shelf references and layout paths and rectangles are stored in `%LOCALAPPDATA%\RustBar\settings.json`. Activity, window titles, previews and focus sessions are not persisted by RustBar. Close the app before editing the file.

## Build and test

Use Windows x64 with Visual Studio C++ Build Tools, a Windows SDK and rustup. The repository pins Rust 1.101.0. Cargo.lock records the resolved dependencies.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
.\target\release\rustbar.exe --panel
```

## Windows notification access

The portable executable does not carry package identity. The optional MSIX manifest declares the Windows userNotificationListener capability. Run `.\packaging\build.ps1` after compiling the release executable with the Windows SDK installed.

This produces an unsigned package. Installation requires appropriate signing and trust for the manifest publisher. No certificate, trust policy or notification permission is installed by the build script. Access must be granted by the user. Source app activation depends on support for its Windows app identity.

## Optional integration tests

Run the following separately in an interactive Windows desktop session. Ordinary tests skip desktop fixtures and real model sessions.

```powershell
cargo test --release --locked real_explorer_merge -- --ignored --nocapture
cargo test --release --locked tray_inventory -- --ignored --nocapture
cargo test --release --locked native_shell_cycle -- --ignored --nocapture
cargo test --release --locked messaging_preflight -- --ignored --nocapture
.\packaging\test-reply.ps1
.\packaging\test-toast.ps1
cargo test --release --locked interactive_startup -- --ignored --nocapture
cargo test --release --locked console::live_agents::codex -- --ignored --nocapture
cargo test --release --locked console::live_agents::claude -- --ignored --nocapture
```

The native tray test creates a disposable Windows desktop, leaves the current desktop visible and verifies a second client process. The messaging preflight only looks for an exact “RustBar test” marker under recognized self-chat labels. It does not send anything. Zero matches means no live messaging test was possible. The local fixture checks stale-target and empty-text rejection. The toast fixture temporarily registers a unique per-user test AppUserModelID, posts a silent Windows notification and checks the exact reply in a local callback. It only targets its own unique marker. It removes its registration on exit. The two live model tests each use the installed CLI, existing sign-in and model quota for one synthetic request in a temporary directory. They do not submit project files. The interactive startup test opens the actual CLIs without answering trust prompts.

## Source map

| File | Responsibility |
| --- | --- |
| src/boards.rs and src/view/board.rs | Board data, drag handling, editing, plugin discovery and validation |
| src/console.rs | ConPTY and VT screen parsing |
| src/integrations.rs | Windows clipboard history and notification listener |
| src/workbench.rs and src/view/studio.rs | Workspace state, dashboard, shell, shelf, Git tools and theme controls |
| src/services.rs | Opt-in HTTPS feeds and JSON field mapping |
| src/tray_catalog.rs | Automatic discovery results, ordering and stale scan rejection |
| src/native_tray.rs | Native registration host, tray protocol and isolated desktop tests |
| src/controls.rs | Audio endpoint, power and network status |
| src/taskbar.rs | Taskbar mode and visibility recovery |
| src/main.rs | GPUI lifecycle, input, event delivery and dashboard state |
| src/desktop.rs | Window discovery, icon cache, CPU and memory samples, displays and positioning |
| src/surfaces.rs and src/view/surfaces.rs | Tray controls, identity checks, native replies and the Activity interface |
| src/shell.rs | Notification area icon, deferred window placement and DWM thumbnail lifetime |
| src/media.rs | Windows media session worker and transport commands |
| src/launcher.rs | Start menu shortcut discovery, ranking and launch |
| src/model.rs | Countdown, CPU sample validation and search normalization |
| src/view.rs and src/art.rs | Dashboard, dock, animations and vector artwork |
| src/settings.rs | Preference defaults, validation and storage |
| src/i18n.rs and locales | Embedded English and Turkish dictionaries |

To add a locale, copy `locales/en.json`, translate the values, register the catalog in `src/i18n.rs`, extend the language choices in `src/view.rs` and update language validation in `src/settings.rs`. Run the catalog parity test before distribution.

## Current limits

The dock stays above other windows and can overlap full-screen apps. The dashboard is designed for at least 1100 × 680 logical pixels. Narrower displays use an icon rail and may clip controls. Windows may block activation, resizing or previews of protected, minimized or elevated windows. Some packaged apps expose a shared executable and may not reopen correctly from an executable pin. The tray icon controls RustBar only. Visual effects depend on Windows composition and transparency settings. The portable executable is unsigned.
