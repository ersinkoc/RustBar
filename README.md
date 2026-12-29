# RustBar

RustBar is a floating Windows 11 dock and desktop dashboard built with Rust, GPUI and Win32. It runs alongside Explorer by default. An optional taskbar mode occupies the existing primary Windows taskbar area for the current session. No service or startup changes are required.

## Run

Extract the portable archive and open `rustbar.exe`. Select **RustBar** on the dock to expand the dashboard. Use **Quit** in the top right to exit. The tray icon toggles the dashboard on left-click and opens **Customize** on right-click.

```powershell
.\rustbar.exe --panel
.\rustbar.exe --boards
.\rustbar.exe --taskbar
.\rustbar.exe --restore
.\rustbar.exe --top
.\rustbar.exe --bottom
```

The position flags override the saved edge at launch. Combine one with `--panel` to open the dashboard immediately.

## Boards

Open the grid icon on the dock or launch with `--boards`. Studio and Monitor are starting layouts. Create up to 12 named boards with six slots each. Use the arrows or Left and Right keys to change pages. Select a board title to rename it. Enter saves and Escape cancels. Deleting a page requires a second click.

- Drag a card by its heading onto another card to exchange their positions. Drag a pinned executable over a different pin to swap their dock order.
- Use the three dots to choose from ten built-in widgets or local data plugins. The [plugin guide](PLUGINS.md) includes the JSON protocol and a live system drive example.
- The Tasks widget stores a shared checklist. Choose Add task, type a title and press Enter. Clicking a task removes it.
- Layout saves one shared snapshot of visible, non-minimized desktop windows. Restore matches open windows by executable path and occurrence, then scales their rectangles to the available work areas. Multiple windows of the same app may change order. Missing apps are skipped. Restore affects real windows across displays.
- A recent activity update takes over the status area for eight seconds. After that the dock prioritizes the focus timer, active playback, the pinned data plugin and CPU usage in that order.

## Optional taskbar mode

Choose **Customize → Use as taskbar** or launch with `--taskbar`. RustBar takes the primary bottom taskbar's existing strip. Secondary Windows taskbars stay in place. The normal floating position is retained. The mode is session-only and requires a visible, supported bottom taskbar with a matching work area. An incompatible configuration leaves the dock floating.

Choose **Restore Windows taskbar** under Customize, switch display or edge, or quit RustBar to restore Explorer. A separate RustBar guard process restores the bar if the UI process terminates. If both processes are terminated or the shell is interrupted, run `rustbar.exe --restore` to explicitly show the primary taskbar. The Windows notification area is hidden with the primary taskbar. Restore it to access other applications’ tray menus.

## Desktop workflow

- **Overview** lists five windows per page. Type to filter by title or application. Left and Right change pages. Enter activates the first result on the current page. Escape clears a query or closes the panel.
- **Window management** uses DWM thumbnails. Hover over a window row or a running app icon while Overview is open. Click the preview to switch. Snap left, Fill and Snap right move the selected window to the chosen display. Fill uses the display work area. Clicking the active task minimizes it.
- **Pins** keep up to six desktop executables on the dock. Use the pin beside a window title. Select a pinned icon to switch to an existing window or start the executable. Remove a pin in Customize. Pins store executable paths without launch arguments.
- **Launcher** indexes local Start menu shortcuts for the current user and all users at startup. Type one or more words and press Enter to open the first match. Quick access includes File Explorer, Task Manager and Windows settings.
- **Focus** supports 15, 25 and 50 minute sessions, pause, resume and reset. Changing duration resets the session. The dock shows the countdown while the dashboard is closed.
- **Media** reads the current Windows media session. Cover art, a cover-derived accent, elapsed time, duration, ten-second seeks, previous, play or pause and next depend on the active player. RustBar does not provide audio content.
- **Activity** retains the last 24 media changes, completed focus sessions and relevant errors in memory. An unread event takes priority in the dock status area. Select the status area to read it. This feed does not read other apps' Windows notifications.
- **System** shows CPU usage over the last 40 samples and current physical memory usage. Sampling runs roughly once per second.

## Personalization

Open **Customize** to choose Violet, Lagoon or Ember, switch between Mica, Acrylic and Solid, disable motion, change the display or edge and toggle individual widgets. Display cycles through connected monitors. One dock is active at a time. Windows from every monitor appear in the same list.

English is the default. Turkish is available in **Customize → Language**. Preferences, pins, board definitions, checklist text and layout paths and rectangles are stored in `%LOCALAPPDATA%\RustBar\settings.json`. Activity, window titles, previews and focus sessions are not persisted by RustBar. Close the app before editing the file.

## Build and test

Use Windows x64 with Visual Studio C++ Build Tools, a Windows SDK and rustup. The repository pins Rust 1.101.0. Cargo.lock records the resolved dependencies.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
.\target\release\rustbar.exe --panel
```

## Source map

| File | Responsibility |
| --- | --- |
| src/boards.rs and src/view/board.rs | Board data, drag handling, editing, plugin discovery and validation |
| src/taskbar.rs | Taskbar mode and visibility recovery |
| src/main.rs | GPUI lifecycle, input, event delivery and dashboard state |
| src/desktop.rs | Window discovery, icon cache, CPU and memory samples, displays and positioning |
| src/shell.rs | Notification area icon, deferred window placement and DWM thumbnail lifetime |
| src/media.rs | Windows media session worker and transport commands |
| src/launcher.rs | Start menu shortcut discovery, ranking and launch |
| src/model.rs | Countdown, CPU sample validation and search normalization |
| src/view.rs and src/art.rs | Dashboard, dock, animations and vector artwork |
| src/settings.rs | Preference defaults, validation and storage |
| src/i18n.rs and locales | Embedded English and Turkish dictionaries |

To add a locale, copy `locales/en.json`, translate the values, register the catalog in `src/i18n.rs`, extend the language choices in `src/view.rs` and update language validation in `src/settings.rs`. Run the catalog parity test before distribution.

## Current limits

The dock stays above other windows and can overlap full-screen apps. The dashboard is designed for at least 960 × 600 logical pixels. Windows may block activation, resizing or previews of protected, minimized or elevated windows. Some packaged apps expose a shared executable and may not reopen correctly from an executable pin. The tray icon controls RustBar only. Visual effects depend on Windows composition and transparency settings. The portable executable is unsigned.
