# RustBar

[![Windows verification](https://github.com/ersinkoc/RustBar/actions/workflows/windows.yml/badge.svg)](https://github.com/ersinkoc/RustBar/actions/workflows/windows.yml) · [Releases](https://github.com/ersinkoc/RustBar/releases) · [Roadmap](ROADMAP.md) · [Performance](docs/PERFORMANCE.md) · [Architecture decisions](docs/adr/README.md)

**A floating dock and desktop dashboard for Windows 11.** Switch windows, track a download and start a focus timer from one Rust and GPUI application. RustBar runs from a portable folder without installing a service or changing startup settings.

![RustBar Home with the Twilight landscape, system history, focus timer and tasks](docs/screenshots/home.png)

| [Activity Island](#activity-island) | [Theme store](#personalization) |
| --- | --- |
| [![Transfer progress and device indicators above the dock](docs/screenshots/island.png)](docs/screenshots/island.png) | [![Eight themes and a preview of Tidal Glass](docs/screenshots/themes.png)](docs/screenshots/themes.png) |
| Follow transfers, media and calls without leaving your current window. | Preview a palette, save favorites and switch scenes. |

[Launcher](#home-and-launcher) · [Notifications](#notification-center-20) · [Widgets and SDK](PLUGINS.md) · [System tray](TRAY.md) · [Build from source](#build-and-test)

Home adapts to narrow displays. Use the palette to edit the dashboard and the close button to return to the dock. The illuminated 24-hour scale follows local time. The CPU graph leaves unobserved samples empty.

[100% layout](docs/screenshots/layout-100.png) · [150% layout](docs/screenshots/layout-150.png) · [200% layout](docs/screenshots/layout-200.png) · [120 Hz scheduling and remaining stalls](docs/SCHEDULER.md) · [Paired clock measurements](docs/CLOCK.md) · [Earlier interval audit](docs/INTERVALS.md) · [Earlier output markers](docs/OUTPUT.md) · [4K presentation trace](docs/PRESENTATION.md)

Screenshots use the English interface and sample activities. English is the default language.

## Taskbar coverage and transparent panels

![The centered dashboard and full-width dock with transparent sides](docs/screenshots/taskbar.png)

In taskbar mode the side areas beside the dashboard belong to the desktop. Click through them to work in other apps. RustBar clips the window to the dock, dashboard and active Island even when Windows transparency effects are disabled. Only the taskbar strip is opaque from edge to edge. Its light follows the pointer while the covered Windows icons stay out of sight. The floating dock retains its three rounded surfaces.

## Install or update

On Windows 11 x64, run this in PowerShell 5.1 or later. No administrator access is required.

```powershell
& ([scriptblock]::Create((Invoke-RestMethod 'https://raw.githubusercontent.com/ersinkoc/RustBar/main/install.ps1'))) -Launch
```

This command executes the [installer](install.ps1) from the main branch. To review it first, download [install.ps1](https://github.com/ersinkoc/RustBar/releases/latest/download/install.ps1) and run it locally. Quit RustBar before an update and rerun the same command. Even a previously saved script looks up the latest stable GitHub release each time.

The installer checks the ZIP's SHA-256 and executable version, then installs only `rustbar.exe` under `%LOCALAPPDATA%\Programs\RustBar` and creates a Start menu shortcut. It leaves login settings alone. The executable is unsigned. A checksum verifies file integrity and does not authenticate the publisher.

```powershell
.\install.ps1                         # Install or update
.\install.ps1 -Repair                 # Download and replace the managed executable
.\install.ps1 -Uninstall              # Keep settings, plugins and personal files
.\install.ps1 -InstallDir D:\Apps\RustBar -NoShortcut
```

Use the same custom directory for future runs. The installer refuses to overwrite an unmanaged executable or downgrade a newer version. For offline installation, put the official ZIP and its matching `.sha256` file together and pass the ZIP path to `-PackagePath`. The portable ZIP also contains the SDK, examples and documentation.

### In-app updates

![Updates with automatic checks and release protection](docs/screenshots/updates.png)

When a verified update is staged, select the [blue download arrow on the bar](docs/screenshots/update-badge.png) to open **Updates**. Opening the panel does not restart RustBar.

From 0.3.13, open **Updates** or run `rustbar.exe --updates`. **Check for updates** stages a newer stable executable. Automatic updates are off by default. When enabled, RustBar checks after 15 seconds and every six hours, then applies a staged update on the next normal launch. **Restart and install** applies it immediately after you close any running terminals.

RustBar verifies the signed Windows x64 metadata and SHA-256 before switching files. Interrupted transfers resume on the next check when supported. A successful in-app upgrade keeps one previous executable in `.rustbar-update` beside RustBar. Confirm **Roll back** to restore it and pause automatic updates. The ZIP installer, documentation, SDK, themes and widgets have separate update paths.

## Run

For published builds, download the Windows x64 ZIP and matching `.sha256` file from [Releases](https://github.com/ersinkoc/RustBar/releases). The executable is unsigned. Compare the output of `Get-FileHash` with the checksum before extracting.

Extract the portable archive and open `rustbar.exe`. Select the RustBar mark on the dock to expand the dashboard. Use **Quit** at the bottom of the navigation rail to exit. The tray icon toggles the dashboard on left-click and opens **Customize** on right-click.

```powershell
.\rustbar.exe --panel
.\rustbar.exe --overview
.\rustbar.exe --desktops
.\rustbar.exe --themes
.\rustbar.exe --versions
.\rustbar.exe --island --no-audio
.\rustbar.exe --island-live
.\rustbar.exe --island-wide
.\rustbar.exe --meeting
.\rustbar.exe --island-downloads
.\rustbar.exe --island-power
.\rustbar.exe --island-agents
.\rustbar.exe --all-displays
.\rustbar.exe --auto-hide
.\rustbar.exe --show-dock
.\rustbar.exe --glance
.\rustbar.exe --launcher
.\rustbar.exe --commands
.\rustbar.exe --agenda
.\rustbar.exe --media
.\rustbar.exe --quick-tray
.\rustbar.exe --arrange-tray
.\rustbar.exe --verify-tray
.\rustbar.exe --no-audio --test-chats
.\rustbar.exe --auto --tray
.\rustbar.exe --standalone --tray
.\rustbar.exe --orbit --panel
.\rustbar.exe --beacon --panel
.\rustbar.exe --metro --panel
.\rustbar.exe --coast --panel
.\rustbar.exe --boards
.\rustbar.exe --taskbar
.\rustbar.exe --restore
.\rustbar.exe --top
.\rustbar.exe --bottom
```

Use --no-audio to skip the output meter and all volume and mute requests for this session. This leaves Windows settings untouched. Media metadata and transport buttons remain available. Neither the output meter nor the volume controls use microphone input.

### Floating controls

On displays with at least 850 logical pixels of dock space, RustBar uses three rounded window regions. The spaces between them pass clicks to the desktop. Select the logo for the full dashboard, the status area for the **Activity Island**, the clock for **Glance**, the magnifier for the launcher and the chevron for tray controls. The speaker toggles mute. The short bar chart shows CPU samples or recent output peaks during playback. Right-click the floating status area to jump directly to Glance or a recent alert.

**Glance** shows local time, playback controls when a media session is available, a focus timer otherwise, CPU and memory usage, app shortcuts and master volume. The calendar button switches to **Agenda**, with a Monday-first week strip, a focus timer and the shared task list. Click a task to complete it. Use the grid button to go back, Home for the dashboard or Escape to collapse. The compact panel scrolls on short displays.

### Activity Island

![Island System page with CPU and memory history and three sample windows](docs/screenshots/island-system.png)

**System** shows current CPU and memory use with average and peak values from up to 40 paired readings. The wide view displays the sample count. Each series uses its own accent and a highlighted endpoint.

![Focus countdown with two transfers and two sample agent sessions](docs/screenshots/island-focus.png)

[Watch the transparent Island animation](docs/screenshots/island-motion.webp) · [Native 120 Hz results](docs/NATIVE.md) · [Scheduling traces](docs/PACING.md) · [Earlier dock comparison](docs/DOCK.md)

On displays with enough vertical space, the floating dock reserves a 424 logical pixel surface for the Island so the first expansion can reuse the same window. In floating mode, Windows clips the area outside the Island and the gaps between the three dock sections. Clicks in those gaps reach the desktop or window behind RustBar. The panel and controls keep their own colors. The English PNG previews and animated WebP preserve the transparent areas, so a viewer's background can show through.

RustBar follows the display clock during motion even when another app has focus. On a 4K 120 Hz display, removing the inactive window cap increased GPUI callbacks from 29.75 to 119.25 per second. The initial 0.3.7 run had 17 intervals longer than 12.5 ms in 12 seconds. See the [0.3.44 timing investigation](docs/GLASS-TIMING.md) for newer results. These measurements track callbacks, not GPU presentation.

The compact view and expanded deck share a window surface. Only the visible panel and dock receive clicks. Drag the grip to resize. Power and download progress use segmented meters, with an independent animation for charging. Turn off **Motion** to keep the readouts without the moving highlights. See the [0.3.4 timing comparison](docs/ISLAND.md).

Click the dock status or launch with --island. The capsule opens above a bottom dock or below a top dock. The status button toggles it. The close button and Escape dismiss it. Scroll over the status or the tab row to cycle activities. Left and Right cycle when RustBar has keyboard focus. The open button goes to the full view for the selected activity. Gaps around the panel pass pointer input through to the desktop.

- **Live** brings downloads, power, agent sessions, media, focus and recent activity into one view. Select any tile to inspect it. The dock count includes individual active transfers and agent sessions, playback, a running focus timer, charging or low battery, and unread activity. When several are active, opening the status area starts here. A manual selection stays in place.
- **Downloads** shows current-user Windows BITS downloads and recent partial files in the Windows Downloads folder. Cycle through entries with the arrow. The open button opens the Downloads folder, which may differ from a BITS job's destination.
- **Power** shows Windows battery capacity, charging status, battery saver and the remaining time when reported. The animation uses the Windows charging flag. Connecting AC power alone does not trigger it. The open button goes to Windows power settings.
- **Agents** lists Codex, Claude and Gemini sessions started inside RustBar. Select a session and choose **Terminal** to return to it. The chart shows recent terminal output volume on a logarithmic scale. A redraw can produce output. The chart cannot establish task completion or token usage. The island receives output counts, elapsed time and process state without terminal text.
- **Media** uses the current Windows playback session for artwork, position and transport controls. If artwork is unavailable, the current scene appears instead.
- **Focus** shares the dashboard timer. Start, pause, resume or reset without opening the dashboard.
- **System** compares the latest CPU and memory samples.
- **Activity** reads RustBar's in-memory feed. Select the arrow to cycle through earlier items. This feed is separate from Windows Notification Center.

#### Expanded Island

![Three simultaneous file operations with individual progress meters](docs/screenshots/island-files.png)

Choose **Devices → Files** or select the file operation tile. Each visible operation gets its own number, progress meter and landscape. The header follows the foreground operation when Windows identifies one. Scroll horizontally for more jobs. RustBar keeps window and control identifiers in memory without saving filenames. A progress window that disappears leaves the list. Only a reported 100% reading displays **Complete**. Windows may expose only an aggregate percentage for a grouped dialog.

![Island charging preview with an aurora backdrop and four device cards](docs/screenshots/island-power.png)

The transfer, power and agent panels use compact versions of the bundled landscapes. RustBar prepares these textures in the background and shares them across cards. The screenshot uses sample battery and device data.

Use the diagonal arrows or start with `--island-wide`. Pull the small grip away from the dock to expand, or back toward the dock to collapse. Up and Down follow the same direction. Tab opens the lower section and cycles its four views. The top section keeps the selected activity in place.

- **Windows** shows three live DWM previews per page. Page Up and Page Down change pages. Select a thumbnail to focus its window. Middle-click a running dock icon to inspect its group. **All windows** clears that filter. **Task view** opens Overview and the virtual desktop strip. Minimized and protected windows can have limited or blank thumbnails.
- **Live** lists individual transfers, agent sessions, media and focus. Select an entry to show its details above the list.
- **Devices** shows microphone and camera usage indications, separate classic Bluetooth and Bluetooth Low Energy counts, and a file operation progress ring. Select a device to open its Windows settings. The display shortcut opens display settings.
- **Meeting** provides direct controls for a supported call toolbar. Open it with `--meeting` or select the tab in the expanded Island.

### Meeting and screen sharing

RustBar looks for visible English or Turkish Windows UI Automation buttons in Teams, Zoom, Webex and Discord desktop windows. Keep the meeting toolbar visible. Use the app selector to cycle between detected calls. The arrow beside the app name focuses its window. The refresh button runs another check. RustBar only inspects the toolbar while the Meeting tab is open.

Select a control to mute, stop video or stop sharing. To unmute, start video, request sharing or leave, click the same control again within five seconds. **Cancel** clears the request. When the client presents a sharing picker, choose the intended source there. RustBar never chooses a display, captures screen contents or dismisses client confirmation dialogs. Zoom host controls labeled End open the client’s end options and require confirmation. Zoom controls without a runtime ID are bound to their meeting window, exact action label, legacy child ID and screen bounds. The client decides whether a request succeeds. The Island updates from the next observed toolbar state.

The app must expose a unique leave button and at least one other supported action. Hidden controls, ambiguous labels, unsupported languages, separate presentation toolbars and client changes may prevent detection. RustBar checks the window owner, button identities and action labels again before invoking a control. It does not send global hotkeys or change system-wide microphone settings. Disabled buttons mean the action is unavailable.

### Device and transfer indicators

Device checks run about every three seconds while the Island is open or Island alerts are enabled. The indicators use current-user Windows capability timestamps. They can lag or omit applications. RustBar does not open a camera or microphone, change device permissions, perform Bluetooth discovery, or read copied files. The first Bluetooth number is the classic connection count and the LE number comes from Windows device enumeration. The two counts may include the same physical device. A dash indicates missing data.

The file indicator reads the percentage of a visible Windows Shell operation. It supports numeric window captions with a percent sign before or after the number and Explorer progress bars that expose a numeric range. Only the first supported operation is displayed. Brief transfers can finish between samples. These operations are independent of the download monitor.

Enable **Customize → Hover previews** to show grouped windows after hovering over a running icon for about half a second. These temporary previews close after five seconds of inactivity. This option starts off.

Enable **Customize → Island alerts** to show recent RustBar events for six seconds on the collapsed dock. Alerts are off by default. Picking a tab keeps the capsule open. An alert does not replace a manually opened capsule or wake a hidden dock.

The download monitor is read-only. Run with --no-downloads to skip it for this session. It samples a visible collapsed dock at roughly six-second intervals and an open island at roughly two-second intervals. It checks up to 128 current-user BITS jobs and up to 64 recently modified .crdownload, .part and .opdownload files directly in Downloads. File names and byte counts remain in memory. Partial files disappear from the list after two minutes without a write. File growth is an estimate and can be affected by preallocation. Only a known BITS total enables percentages and completion estimates. No browser history, network traffic or file contents are read. Transfers outside these sources may not appear.

With Island alerts enabled, a power-source or charging change and crossings of the 20% and 10% low-battery thresholds can show the Power panel briefly. Disable Motion to stop the charging sweep and animated gauge.

### Media and motion

Move the pointer over pinned shortcuts or running groups to magnify the closest icons. Neighboring icons respond with a smaller lift. Dock lighting and the Home landscape follow the pointer using a damped spring. Artwork contributes a dominant midtone to media colors. The Live playback strip uses output peaks when available. Hit targets stay fixed during motion. The renderer integrates a damped spring with elapsed time and stops requesting lens frames once it settles. **Customize → Motion → Off** disables magnification, the capsule's animated background and spring transitions.

| Vinyl | Halo | Horizon |
| --- | --- | --- |
| ![Record sleeve and reflective vinyl](docs/screenshots/media.png) | ![Halo and radial output peaks](docs/screenshots/halo.png) | ![Horizon landscape with mirrored peaks and a progress dial](docs/screenshots/horizon.png) |

[Watch the three player layouts in motion](docs/screenshots/player-motion.webp). This silent preview uses simulated output levels and sample track metadata.

Select the music note in Glance, click the cover or launch with --media. Select **Vinyl** for a sleeve, rotating record and animated ribbons. Select **Halo** for a circular playback arc. **Horizon** expands the artwork into a landscape with a 96-tick elapsed-time dial and mirrored output meters. The bars reflect recent device peaks and do not predict the rest of the track. The choice is saved locally. Click the timeline to seek when the player exposes a duration and supports positioning. The Halo ring and horizontal bars show the most recent 48 peak readings from the default multimedia output. These reflect the combined output of the device, including other applications. RustBar samples amplitude about every 40 ms while a visible player is running with motion enabled. It never opens the microphone or records audio. When a device is unavailable the trace settles to a flat line. Use the back button or Escape to return to Glance.

New RustBar activity appears as a five-second banner while a panel is open. Click it to open Activity or use × to hide the banner. This keeps the entry in Activity. Turn off **Customize → Motion** to disable animated transitions and the live meter. Windows alert text is read on demand or during an explicitly enabled live session. The optional dock ticker reads metadata separately.

The position flags override the saved edge at launch. Combine one with `--panel` to open the dashboard immediately.

## Window groups and displays

![Secondary monitor strip with the active task, page selector and clock](docs/screenshots/strip.png)

The main dock groups windows by executable path, falling back to process identity if the path is unavailable. A single window keeps the usual activate or minimize behavior. Click a group with several windows or right-click a running app to open its previews. Drag a running group onto another to change its position. Groups without an executable path keep session-only positions. Pinned shortcuts have their own saved order.

#### Apps sharing a window host

RustBar now checks the child processes of each ApplicationFrameHost window. A unique Windows application ID keeps the app separate in the dock, saved window layouts and pins. Selecting a closed packaged pin asks Windows to activate that ID. A window with no unambiguous ID remains selectable on its own and cannot be pinned to the generic host.

#### Virtual desktops

![Overview with desktop destinations and six sample window previews](docs/screenshots/overview.png)

Use the arrow keys to select a preview and choose **Move** on the destination desktop. The highlighted card identifies the selected window. To limit Overview to one process at launch, use `--overview --overview-pid=1234` with its Windows process ID. Select **All windows** to clear the filter. Pinning temporarily gives RustBar an application window so Windows can track it across desktops. It may appear in Alt+Tab and the taskbar until unpinned.

Open **Overview** with `--desktops` or `/desktops` in the launcher. Each landscape represents one Windows desktop. Landscapes are decorative. The window previews below belong to the current desktop. Select a desktop name to switch. **New desktop** creates a separate workspace. Select the pencil to edit a name, Enter to save or Escape to cancel. Closing an inactive desktop requires confirmation and moves its windows to the current desktop. The current desktop cannot be removed here.

Drag a window preview to another desktop. Ctrl+Left and Ctrl+Right cycle desktops with Overview focused. Add Shift to move the selected window there instead. Turn on **RustBar on all desktops** to pin the current RustBar window across desktops. Windows can refuse moves for protected, elevated or pinned windows.

This integration uses the version-sensitive Windows shell interfaces in winvd. It targets Windows 11 build 26100.2605 or later. When enumeration fails, use the native **Task view** fallback. Desktop names and order are managed by Windows.

Open **Overview** or use --overview for a six-window grid. Press the arrow keys to select, Page Up or Page Down to change pages, and Enter to focus the selected window. Choose an application name to filter the grid. Escape returns to all groups or collapses the panel. Windows supplies DWM thumbnails. Minimized windows may show a cached image and some applications restrict previews.

**Customize → Auto-hide** applies to the floating dock. **Maximized** hides it when a maximized foreground window overlaps its center or a borderless foreground application covers the work area. **Always** hides it after about one second away. Move the pointer to the center handle to reveal it. Use --auto-hide or --show-dock at launch. Opening a panel or enabling full taskbar mode disables this handle behavior.

### RustBar Drop

Open **Drop** or start with `--drop`. Choose a private IPv4 address on a trusted
network. To receive files, choose a local NTFS folder. Select **Start session**,
scan the QR and verify the full certificate fingerprint on your phone. The
session has a self-signed certificate. If the browser cannot authenticate it,
stop. See the [trust and transfer guide](docs/DROP.md) before sharing.

![Drop pairing screen with a nonfunctional sample QR](docs/screenshots/drop.png)

Choose **Request pairing** on the phone and check both six-digit codes before
approving on the PC. Select files or drag them into Drop. You can also drag a
Shelf item onto **Drag here to share**. The phone chooses what to download.
Received files appear on Shelf. Text and links require explicit actions.

![Paired device showing a sample queue and text sharing](docs/screenshots/drop-connected.png)

### Smart performance

Open **Performance** from the sidebar, choose **Customize → Smart performance**
or start RustBar with `--performance`. All three switches default to on.

![Smart performance with per-display coverage, idle timing and power controls](docs/screenshots/performance.png)

- **Idle refresh** slows routine dock redraws to once every five seconds after
  15, 30 or 60 seconds without keyboard or pointer input. The default is 30.
  Windows reports the last input time. No keystrokes or pointer locations are
  saved. Panels, active Island pages and incoming events can still redraw.
  **Wake to render** measures time from handling a wake to the start of rendering.
- **Battery saver** pauses decorative motion and level meters while Windows
  reports power saving. Turning this switch off never overrides the RustBar
  Motion preference or the Windows client-area animation setting.
- **Session lock** hides the main surface and extra strips. On unlock, the
  first notification snapshot establishes a fresh baseline without replaying
  alerts. This behavior is independent of the three switches.

**Fullscreen pause** works independently of auto-hide. When the foreground application's client area covers an entire monitor, RustBar hides its collapsed dock or taskbar overlay there, pauses dock animation and output level sampling, and suppresses RustBar notification previews. Windows notification settings stay unchanged. The dock returns without requesting focus. Additional task strips follow their own display on the next display refresh. Open the dashboard from the tray to override the pause or launch with `--show-dock` to skip fullscreen detection for this session.

**Customize → Extra taskbars** or --all-displays adds a task strip on each other monitor. Each strip lists the windows assigned to that monitor, with a local clock and its own paging. Select the numbered display control to move that strip between top and bottom. Drag running groups on the main dock to save their order. RustBar associates the order and strip edge with the Windows monitor interface when it is available. The visible display number can change when monitors reconnect. Only executable paths are saved for ordering. Selecting an entry activates or minimizes the window. The main dock still lists all displays. The strips share one collector and tray host. They do not reserve desktop space or replace secondary Windows taskbars.

## Home and launcher

![Keyboard selection in the command launcher](docs/screenshots/commands.png)

Type `/` to browse commands. Move with the arrow keys and press **Enter** to open the highlighted result.

Home shows local time, quick actions, live CPU history, the current focus session and your checklist. Start typing on Home to search. Select Applications, Windows, Tabs, Shelf, Commands or Calculator. The launcher shows eight results per page. Use the arrow keys to select a result, Page Up and Page Down to move eight places, or Home and End to jump to the ends. Enter opens the selected result. Selecting a category starts a fresh query. The detail panel describes the selected item. Application icons load on demand from local Start menu shortcuts.

Select **Tabs** to request a snapshot of tab titles exposed through Windows UI Automation by Chrome, Edge and Firefox. Select **Tabs** again to refresh. Private windows may also expose titles. RustBar keeps results in memory until you leave the category or close the dashboard. It skips web documents and does not read browser history. Inaccessible tabs may be absent. A renamed or closed tab may require a refresh. Local two-page switching tests passed in Chrome and Edge. Firefox verification is pending.

| Input | Effect |
| --- | --- |
| App name | Find installed Start menu shortcuts |
| @editor | Search running windows by title or executable |
| `>rustbar` | Search open tabs by title or browser name |
| #report | Search file shelf paths |
| / | List dashboard commands including /git, /terminal and /studio |
| =(30+12)*2 | Calculate locally. Enter copies the answer. |

## Shelf, developer tools and terminal

- Drop files and folders onto **Shelf** to retain up to 40 references. Clicking a reference uses its Windows default handler. Removing it leaves the original intact.
- Open **Shelf** or run `rustbar.exe --shelf`. **Load history** requests up to 25 recent Windows items. Type to filter by content or type. Select a row to preview it, then use **Copy** or Enter. Links stay as text. Hex colors show a swatch and RGB values. [Image previews](docs/screenshots/shelf-image.png) use a thumbnail, while Copy uses the full decoded picture as PNG.
- Pin up to six items across refreshes. The trash icon removes one local entry. **Hide**, leaving Shelf or closing the dashboard forgets the entire snapshot including pins. Windows history can still return those entries. RustBar never saves the snapshot to settings.
- **Clear clipboard** asks for confirmation and clears the current Windows clipboard only if its sequence still matches. It leaves Windows history intact. Camera and microphone labels reflect Windows activity signals and show **Unknown** if unavailable.
- The reader skips text above 64 KiB, images above 4096 pixels per side, and images whose input or normalized PNG exceeds 4 MiB. Each refresh accepts at most 16 MiB of new PNG data.

![Shelf with local files, a pinned color and privacy indicators](docs/screenshots/shelf.png)

### Developer tools

- Drop a folder on **Developer** to choose a project. Refresh reads the current branch, tracked changes and ten recent commits. New terminal sessions start in this directory.
- Start up to four local ConPTY sessions with PowerShell, CMD, Codex, Claude or Gemini. Agent buttons launch the corresponding installed CLI from PATH. They use its existing account and settings. Opening the dashboard does not send prompts. Use Page Up / Down for scrollback and Ctrl+Shift+V to paste as a single line. The viewport is 94 × 23 cells with plain text output. Closing a session or quitting RustBar ends its process. Collapsing the dock leaves sessions running.
- **Studio** offers Twilight, Aurora, Coast, Metro, Beacon and Orbit landscapes, an accent palette, three spacing levels and a custom landscape. Drop a PNG or JPEG up to 12 MiB onto Studio. Use the six scene selectors on Home to change landscapes. New profiles start in Orbit, a mountain observatory scene with animated radio waves and star trails. Beacon features a sweeping lantern and coastal reflections. The station clock shows local time alongside the UTC offset. The marker on the line above the shortcuts moves once per second. Existing scene choices are preserved. Coast features animated water reflections. Twilight, Aurora and Metro use a moving night sky. Motion effects are controlled in **Customize**. HTTPS data sources are disabled by default. See [PLUGINS.md](PLUGINS.md).

### Code snippets and colors

![Local snippet search and color conversion with sample code](docs/screenshots/snippets.png)

Open **Developer → Snippets** or launch `rustbar.exe --snippets`. Type words to match any combination of title, language, tags and code. Use the arrow keys to select a result and Enter to copy its entire body. Choose **New snippet** or Ctrl+N, then Tab between the title, tags and code. Paste with Ctrl+V, use Ctrl+A to select a field for replacement and Ctrl+S to save. Escape cancels editing. Leaving the view discards unsaved work. Deleting a saved entry requires confirmation.

RustBar stores up to 256 snippets as plain text in `%LOCALAPPDATA%\RustBar\snippets.json`. Keep secrets out of this library. The file is limited to 2 MiB and each body to 32 KiB. Preview shows the first 200 lines. A conflicting save or invalid file is refused. Reopen the library after another process edits it. Snippets are never executed or sent to external services.

Start with `rustbar.exe --colors` or select the color input. Paste a hex value with 3, 4, 6 or 8 digits, RGB, RGBA, HSL or HSLA. Alpha follows the blue channel in hex. The [transparent color preview](docs/screenshots/colors.png) shows the same swatch against light and dark backgrounds. Select any output to copy its CSS value.

### Screen Time

![Screen Time with synthetic weekly totals and an application breakdown](docs/screenshots/time-week.png)

Choose **Screen Time** in the sidebar, enter **/screen-time** in the launcher or run **rustbar.exe --screen-time**. Tracking is off by default. Choose **Start tracking** to begin on this PC. Select a day in **Weekly** to open its [hourly chart](docs/screenshots/screen-time.png). Select an hour for its total, or select an app to filter the bars. The ring shows the six largest shares across all apps. Use the date arrows to browse retained periods and click the date to return to today.

RustBar estimates active time from consecutive foreground samples while it runs. It skips its own windows, unrecognized windows, minimized apps, intervals across app switches, input inactivity of at least one minute and sampling gaps over four seconds. The counter uses elapsed time and groups samples by local date and hour. Weeks begin on Monday. It does not import historical Windows activity. Short visits and unattended media playback can be undercounted.

[Privacy controls](docs/screenshots/time-privacy.png) let you pause, retain 7, 30 (default) or 90 days including today, or exclude apps. Excluding a name deletes its recorded totals. Same-name applications share the rule. Shortening retention deletes older days immediately from the report. **Clear history** requires confirmation, stops tracking and preserves exclusions.

App names, hourly totals, exclusions and preferences are stored locally in plain JSON at `%LOCALAPPDATA%\RustBar\screen-time.json`. Screen Time does not save window titles, full paths, URLs, keystrokes or screenshots. Only the last input time is checked. Checkpoints run about every 30 seconds with additional saves for privacy changes and normal tracker shutdown. A crash can lose recent samples. A locked or unreadable history disables tracking in that instance.

### Work Sets

![Three example work sets with two displays and a four-window layout](docs/screenshots/work-sets.png)

Open **Work Sets** from the sidebar, enter **/work-sets** in the launcher or run **rustbar.exe --work-sets**. Choose **New set**, type a name, select visible windows and press Enter. Save up to twelve sets of 24 windows each. The pencil lets you rename the set or replace its layout using the current window selection. Removing a set leaves applications running.

**Restore set** checks the current desktop again. It starts each missing application once, waits up to twelve seconds for launched windows, then requests placement by executable or packaged app identity. Minimized windows count as open. Positions are relative to each display's work area and fall back to the first display if a saved monitor is missing. **Cancel** stops pending placement without closing applications already launched.

Window titles appear only in the live selection list. Saved sets contain the name, executable paths or packaged app IDs, display identities, relative bounds and maximized state. RustBar does not save process IDs, window handles, documents, tabs or command-line arguments. A single launch may not recreate every window of a multi-window app. Review unmatched counts after restoration.

### Quick Control Center

![Quick controls with an English media sample, device states and power modes](docs/screenshots/quick-controls.png)

Right-click the volume indicator on the floating dock, use the sliders button on the bar or in the compact system tray, or run **rustbar.exe --quick-controls**. The panel refreshes device information in the background while open.

- Adjust brightness on the dock display in five-point steps when one physical monitor reports a usable range. Unsupported displays open Windows display settings.
- Select the power mode for the current AC or battery source on supported Windows builds. **Dark apps** changes the current user's Windows app color preference. Apps may apply it on restart.
- Use media transport, adjust output volume or mute the default communications microphone. **Audio output** lists active playback devices with individual volume and mute controls. **Choose default** opens Windows Sound settings. The panel does not record microphone audio.
- Wi-Fi and Bluetooth require a second click within five seconds to turn off. Windows can ask for radio access or deny changes. Use the chevrons to open the corresponding settings. With missing or ambiguous hardware RustBar offers settings instead of choosing a device.

### Meeting countdown

![Schedule showing a synthetic design review and the upcoming local meetings](docs/screenshots/schedule.png)

Expand the Island and choose **Schedule**, or start `rustbar.exe --schedule`. Drop a local UTF-8 `.ics` calendar of up to 2 MiB on the panel. RustBar saves the path in settings, reads the file about every 30 seconds and keeps meeting details in memory. Drop a new file to switch calendars. **Disconnect** stops monitoring and clears the active selection.

The first ongoing or upcoming meeting appears above the timeline. Select another card to preview it. On docks at least 1,040 logical pixels wide a countdown appears during the last hour and switches to **Live** at the start. Click it to return to the first meeting. The dock hides meeting titles.

**Join** opens a supported HTTPS meeting link for Google Meet, Microsoft Teams, Zoom or Webex in the default handler. RustBar checks the event again before opening it. The provider may require sign-in or a pre-join screen. RustBar never joins automatically or changes camera and microphone settings.

Use explicit timed events in UTC, local time or an IANA time zone. Unknown zones, ambiguous local times, all-day entries and cancelled events are skipped. A missing end and duration default to 30 minutes. Export individual occurrences for repeating meetings. RustBar does not expand recurrence rules, sync accounts or fetch remote calendars.

### Pull to peek

![The pull handle beside Search and the temporary Shelf shortcut](docs/screenshots/recent-dock.png)

On the collapsed floating dock, hold the [mint chevron beside Search](docs/screenshots/pull-grip.png) and pull 18 logical pixels toward the center of the screen. On the full taskbar the handle is beside Home. Release the mouse or press Escape to return. Losing capture, switching focus or cancelling the gesture also removes the overlay.

RustBar composes [live Windows thumbnails](https://learn.microsoft.com/en-us/windows/win32/dwm/thumbnail-ovw) on the dock monitor with the front eligible window omitted. The original windows stay in place. The preview is read-only and stays in memory. Protected surfaces, tool windows, minimized applications, other desktops and shell backgrounds unavailable to the compositor may be absent. Without a usable source RustBar leaves the original display visible.

### Temporary Shelf

![Temporary Shelf with synthetic downloads and a screenshot](docs/screenshots/recent.png)

Choose **Shelf → Recent files → Watch folders** or open the panel with `rustbar.exe --recent`. Watching is off by default. Windows Downloads and Screenshots folders are checked about every four seconds on a worker. Initial and rediscovered folders establish a baseline. Files in subfolders, zero-length files and common partial-download names are excluded. Screenshots are recognized by folder and image extension. Two consecutive matching size and modification observations indicate a likely finished file. A paused writer can still look complete.

The counter on a collapsed dock at least 970 logical pixels wide opens the temporary list. RustBar keeps up to twelve cards for ten minutes. Hold **Drag to copy** and drop onto an application that accepts Windows files. RustBar offers [a native Shell copy](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shdodragdrop). Dismissing an item, stopping the watcher or closing RustBar discards references without deleting originals. Only the opt-in preference persists. The existing pinned Shelf remains separate. Use `--no-downloads` to skip folder monitoring for this launch.

### Bluetooth batteries

![Example charge cards including a low battery and an unknown reading](docs/screenshots/batteries.png)

Open the wide Island and select **Devices → Batteries**, or launch `rustbar.exe --batteries`. Scroll sideways for more accessories. Windows Plug and Play device containers group multiple services for the same accessory. The minimum valid battery reading is shown when a device reports several values. Names and device categories help identify headphones, keyboards, mice and controllers. **Unknown** means the driver did not expose a compatible reading. A Windows property can be cached and does not establish a current connection.

The reader checks reported metadata every 30 seconds while Devices or Batteries is visible, or when Island alerts are enabled. A reading at or below 20% issues a low-battery alert once, rearmed above 25% or after removal. No discovery, pairing or connection changes are requested. Screenshots use synthetic names and percentages.

### Dock shapes

![Studio showing the Stage shape, six color palettes and six landscapes](docs/screenshots/shape-4.png)

Choose **Studio → Dock shapes** or launch `rustbar.exe --forms`. Select a shape, a palette and a landscape independently. The large preview uses illustrative shortcuts. Drop a local PNG or JPEG up to 12 MiB onto this page to preview a personal background. Only **Apply** saves changes. The path stays local and RustBar leaves the original image in place. **Reset preview** reloads your current settings. **Undo** restores the last saved appearance, even after restarting.

| Shape | Layout | Floating dock |
| --- | --- | --- |
| [Capsules](docs/screenshots/shape-0.png) | Three rounded sections | ![Capsules](docs/screenshots/form-0.png) |
| [Blocks](docs/screenshots/shape-1.png) | Three softly squared sections | ![Blocks](docs/screenshots/form-1.png) |
| [Ribbon](docs/screenshots/shape-2.png) | One continuous surface | ![Ribbon](docs/screenshots/form-2.png) |
| [Duet](docs/screenshots/shape-3.png) | Apps and shortcuts together, tray separate | ![Duet](docs/screenshots/form-3.png) |
| Stage | Raised center with slim side sections | ![Stage](docs/screenshots/form-4.png) |

Shapes apply to the floating dock at widths of at least 850 logical pixels. The full taskbar keeps its opaque edge and the dashboard keeps its own outline. Changing only the shape preserves the current wallpaper, palette, pins and shortcuts. The center surface stays fixed during magnification. Native pointer regions use the same boundaries as the rendered sections.

### Bar designs

![Studio design gallery with a Developer layout preview](docs/screenshots/designs.png)

Open **Studio → Bar designs** or run `rustbar.exe --designs`. A new profile opens the gallery on its first launch without flags. Select a thumbnail to preview the scene and controls. Only **Apply design** changes the dock. **Undo design** restores the last saved appearance, widget visibility, motion and hide settings, including a previous custom wallpaper. Your pins, boards, tray preferences and saved window layout remain intact.

| Design | Primary controls |
| --- | --- |
| Minimal | Apps, window overview and tray |
| [Classic Windows](docs/screenshots/designs-classic.png) | Full primary taskbar using the existing session lease |
| macOS Style | Centered floating apps with extra pointer magnification |
| Developer | Git, terminal, Docker, CPU and RAM |
| AI Engineer | Active sessions, quota controls and developer tools |
| [Creator](docs/screenshots/designs-creator.png) | Media, color conversion and clipboard shelf |
| Focus | Start or pause, tasks and an hour of quiet |
| Productivity | Calendar, meeting controls and notifications |
| Gaming | GPU load, temperature, CPU, sound and the RustBar UI frame meter |
| System Monitor | Live CPU and memory graphs linked to System |

![Developer dock](docs/screenshots/bar-3.png)
![Focus dock](docs/screenshots/bar-6.png)
![System Monitor dock](docs/screenshots/bar-9.png)

Right-click the floating logo to open the Island. An active notification ticker takes precedence over preset shortcuts. Custom left controls use the split dock at 850 logical pixels or wider. Classic Windows enters taskbar mode for the session. The Windows shell is unchanged. Use `--taskbar` to request that mode again at startup. Other designs return to floating mode.

Gaming reads adapter zero with the system NVIDIA utility at most once every five seconds while selected. Unavailable readings display a dash. Choose **UI FPS** to start a 12-second RustBar callback measurement. It does not collect game frame rates. Quota access, microphone access and clipboard reads remain independent of design selection.

### Developer insights

![Repository statistics, daily npm downloads, the review queue and service health with sample data](docs/screenshots/insights.png)

Open **Developer → Insights** or launch `rustbar.exe --insights`. No source is queried until you request it. All screenshots use fictional data. **Clear**, leaving this panel or changing projects discards the results. Requests already in flight cannot restore discarded data. Cooldowns continue after clearing.

- **GitHub** uses the selected project's GitHub.com origin. Drop a project folder to change it. Select **Read via gh** to retrieve stars, forks, watchers and the combined open issue and pull request count through your signed-in GitHub CLI. Select the repository name to open it.
- **My queue** uses your GitHub.com account across repositories. Choose **Reviews** for open review requests, **My PRs** for pull requests assigned to you or **Issues** for assigned issues. Each filter has its own **Read via gh** button. The count is the matching total. Up to 20 recently updated titles are shown. Select a row to open the original item. Private titles can appear on screen. RustBar keeps them in memory only.
- **npm** starts with `typescript`. Type a public package name such as `@types/node` and press Enter. Escape cancels editing. The [download graph](https://github.com/npm/registry/blob/main/docs/download-counts.md) shows 28 consecutive days. Green bars highlight the newest seven days. The percentage compares those seven days with the previous seven and is omitted when the earlier total is zero. Hover for an exact daily count, click to pin it and click again to return to the total. The package link identifies the displayed series even while editing a new name.
- **Service status** reads the aggregate indicators published by [GitHub](https://www.githubstatus.com/api), [npm](https://status.npmjs.org/api) and [Cloudflare](https://www.cloudflarestatus.com/api). Select a service to open its status page. One unavailable source does not prevent other results.

Refresh limits are 60 seconds per GitHub filter or repository panel, 30 seconds for the npm chart and 120 seconds for service checks. Age measures minutes since the last successful fetch. A failed refresh marks [previous values as stale](docs/screenshots/insights-offline.png). A source without a successful sample displays **Unavailable** after a failed request. Network requests run outside the rendering thread.

### Agent quotas

![Agent quota windows, remaining capacity and reset clocks](docs/screenshots/island-quotas.png)

Open **Island → Agents → Quotas** or launch `rustbar.exe --quotas`. Each provider starts disconnected. Access lasts for this RustBar session. **Sessions** returns to the terminal activity view. The screenshot uses synthetic data.

- **Codex** uses **Connect** to query [account/rateLimits/read](https://developers.openai.com/codex/app-server/) every five minutes via the signed-in Codex app server at `%LOCALAPPDATA%\Programs\OpenAI\Codex\bin\codex.exe`. RustBar starts no model turn. The CLI handles sign-in and service access.
- **Claude** uses **Read file** to read the newer of a local status-line snapshot and `~/.cache/ccstatusline/usage.json`. To supply [Claude Code status line data](https://code.claude.com/docs/en/statusline), pipe its JSON to `rustbar.exe --quota-claude`, or use `pwsh -NoProfile -File "C:\path\to\scripts\quota.ps1" -Claude` as a status-line command. Preserve any existing status line by forwarding only its `rate_limits` field. RustBar never edits Claude settings.
- **Gemini** uses **Read file** for model-specific quota snapshots. Use [Gemini CLI quota information](https://geminicli.com/docs/resources/quota-and-pricing/) from `/stats model` if it supplies both a remaining percentage and a reset. Enter those values with the included PowerShell helper. The following example uses fictional data. Running it replaces the previous Gemini snapshot.

```powershell
./scripts/quota.ps1 -Model gemini-pro -RemainingPercent 58 -ResetsAt ([DateTimeOffset]::Now.AddHours(3))
```

For multiple Gemini models, pipe one JSON document to `rustbar.exe --quota-gemini`. Each item in `buckets` needs a `modelId`, a `remainingFraction` between 0 and 1 and a `resetTime` in RFC 3339 or Unix seconds. This is a local import format. RustBar does not sign into Google or derive limits from token totals.

Local sources refresh every 15 seconds. The two import commands write only the observation time, window or model label, used percentage and reset timestamp under `%LOCALAPPDATA%\RustBar\quotas`. Disconnecting stops reads and clears the displayed provider. Delete the corresponding Claude.json or Gemini.json there to remove its saved snapshot. Imported data is timestamped at receipt, so send only current observations. Files at least 15 minutes old, expired windows and failed reads cannot contribute to alerts or the dock. [See unavailable states](docs/screenshots/quotas-stale.png) and [disconnected controls](docs/screenshots/quotas-off.png).

The dial shows remaining capacity. Bars show usage. Select a row to inspect another window. On bars at least 1040 logical pixels wide, the dock shows the most consumed current window, with a shortcut to all three cards. RustBar alerts once per threshold per provider, window and reset during the session. A first observation at or above 95% emits only the higher warning. Reset timestamps are supplied by the source. When they pass, RustBar waits for a new observation.

### Provider usage

![Example provider report on the Usage tab](docs/screenshots/usage.png)

Open **Developer → Usage** or launch `rustbar.exe --usage`. Drop a single JSON or JSONL report up to 4 MiB. Try [the synthetic example](examples/usage.json). The ring compares input and output counts. Cache reads are displayed separately because providers account for them differently. The center counts accepted records. The dashboard keeps the numeric summary in memory until you clear it, leave the panel or change projects. Importing does not upload the file or send prompts.

| Provider | Supported input | Cost |
| --- | --- | --- |
| [Codex](https://developers.openai.com/blog/eval-skills) | Completed turns in a single `codex exec --json` stream. Sums input and output across reported turns. | Unknown |
| [Claude](https://code.claude.com/docs/en/agent-sdk/typescript) | One successful result with usage. Input excludes separate cache read and cache creation fields. | Reported total_cost_usd when present |
| [Gemini](https://geminicli.com/docs/cli/headless/) | A single stream JSON result event with stats, input_tokens and output_tokens. Extract the final result before import. | Unknown |

A report is a user-supplied snapshot. RustBar cannot verify its provenance or tie it to the active terminal. The PTY badge in the wide Island counts terminal bytes in the last sampling interval. No token or price estimate is derived from bytes.

![GitHub Actions with sample workflows and recent results](docs/screenshots/actions.png)

**Developer → Actions** shows the GitHub.com repository from the selected project's local Git origin. Check the owner and repository, then choose **Read via gh** to request up to 12 runs using the installed GitHub CLI and its current account. Select a row to open the run on GitHub. **Refresh runs** makes a new request. Project refresh or switching folders clears the snapshot. There is no background polling. If access fails, check your connection and GitHub CLI sign-in.

The System tab pairs CPU and memory dials with a 40-sample history. Each highlighted ring marks a peak. The wide view shows changes in percentage points since the last sample. Unrecorded history stays blank.

The Island download trace shows the last 24 speed samples relative to the fastest visible sample. Partial files can show speed even without a known total. Truncation or a gap longer than 15 seconds resets the chart.

![Three sample agent sessions and the terminal output chart](docs/screenshots/island-agents.png)

**Developer → Gemini** detects a native `gemini.exe` or the standard npm installation with `gemini.cmd`, Node.js and the bundled Gemini entry point. The npm path starts Node directly without passing the project directory through a command string. RustBar does not install a CLI or sign in. Refresh after changing the installation. Restart RustBar after changing the system PATH.

## Notification center 2.0

RustBar ranks Windows notifications by creation time before selecting the newest 50. Direct replies still require an unambiguous card and an accessible reply field.

![Grouped sample alerts with an explanation for unavailable inline replies](docs/screenshots/unsupported.png)

### Dock ticker

![Five-second dock notification with a countdown](docs/screenshots/ticker.png)

![Per-app unread counts after the countdown](docs/screenshots/badges.png)

Choose **Activity → Read notifications** to grant Windows access, then **Dock ticker**. This setting lasts until you turn it off, clear Activity or quit. The initial snapshot populates counts silently. Each new batch shows its newest eligible app and unread count for five seconds. The countdown gives way to individual badges. Select a badge to open unread alerts for that source. The **+** count opens all unread sources. In the floating dock, use the small level bars beside the badges to open the Island.

The ticker checks the newest 50 Windows toast records roughly every three seconds. Its background reader skips message bodies. It only uses app labels, identifiers and timestamps. Selecting a badge requests the full Activity snapshot. Counts reflect RustBar's session read state and exclude muted and snoozed alerts. Windows withdrawals disappear on refresh. Running focus sessions and **Quiet** hide the rail and suppress new banners. Access failures turn off the ticker.

[Activity controls](docs/screenshots/feed-center.png) · [Taskbar layout](docs/screenshots/feed-bar.png) · [120 Hz measurements](docs/TICKER-TIMING.md)

### Reading and managing alerts

Open **Activity** with `--activity` and select **Read notifications**. Windows controls listener access. Type to filter by app or message, select a source to narrow the list and click a group heading to collapse it. Expand a card to read more. The arrow opens the app. **× dismisses the matching Windows notification**.

Use **15 min** for a single alert or mute a source to move its alerts to **Later**. Restoring a muted alert also unmutes its source. These filters last only for the current RustBar session. Windows may withdraw an alert before its timer expires. **Live** requests a new snapshot about every eight seconds while this view is open. Leaving stops refresh and clears the active snapshot.

- **Timeline** orders Windows alerts by creation time. **Session history** is off by default. When enabled it retains the latest 100 observed Windows alerts in memory, including dismissed ones, until disabled, cleared or RustBar exits. It only records snapshots requested by the user or Live. Archived alerts cannot be used to dismiss or reply to a withdrawn notification.
- Star a source to prioritize its group. Only the source identifier is saved. The colored dot toggles the local read state. Select **Unread** to filter Windows alerts or **Mark all read** to mark the displayed collection. Local read markers do not modify any messaging account.
- **Quiet for 1 hour** suppresses RustBar banners and transient Island alerts. Windows notification settings remain unchanged. Click again to resume.
- Expand a current Windows alert and choose **Reply**. RustBar checks for a unique matching source and message, then checks the native reply control. Review the recipient before sending. If the mapping fails, use **Find replies**. **Clear all** clears RustBar's local feed and history. It does not dismiss Windows alerts.

## Local Docker inventory

![Docker panel with running and paused sample containers](docs/screenshots/docker.png)

Choose **Developer → Docker** or launch with `rustbar.exe --docker`. The top cards count all, running and other containers. Use the filter for running containers only. **Refresh** requests a new local snapshot. RustBar asks the Docker CLI for names, images, states and status text over the local Windows named pipe. It does not connect to a remote context, start an engine, read container logs or change container state. The sample names above are fictional.

## Git worktrees

![Developer view showing three sample worktrees and a locked branch](docs/screenshots/worktrees.png)

Select **Developer → Worktrees** or start `rustbar.exe --worktrees`. Each row shows the branch or detached commit, full directory and any lock. **Open PowerShell** starts a local terminal in that folder, keeping the dashboard project unchanged. RustBar reads `git worktree list --porcelain -z` without checking out branches or modifying files. Refresh after adding or removing a worktree. Prunable entries have no launch button.

## Frame timing

![Wide Island showing recorded 120 Hz callback intervals](docs/screenshots/frame-meter.png)

Open the wide Island, choose **System → Frame timing** or launch `rustbar.exe --frame-timing`. The 12-second sample starts on the first frame callback. Each of the 96 columns represents the longest callback interval ending in that 125 ms window. Coral marks intervals over one and a half target periods. The target starts at the reported display rate, with a 60 Hz fallback. Common fractional rates reported as 59, 119, 143 or 239 use the next integer. Select the rate to cycle through 60, 90, 120, 144, 165 and 240 Hz and restart sampling. This only changes the comparison threshold. Windows display settings stay unchanged.

The measurement requests callbacks while it runs, then stops. Switching pages, collapsing or closing the Island clears it. Results stay in memory. The graph measures callback timing including its own rendering cost. It cannot certify physical frame delivery. The screenshot replays the [first archived 0.3.21 native pass](docs/WAKE.md).

The adaptive clock offers events while a single UI thread is waiting. Busy or multiple windows use queued clock messages. Use `--queue-clock` for queue-only delivery or `--event-clock` to offer signals even during rendering. A waiting UI has one extra tick to claim a delivered signal before queue fallback. See the [clock comparison and first Island opening](docs/DESKTOP-TIMING.md).

## Publisher verification

![Verified widget publisher and file digests](docs/screenshots/publisher-proof.png)

Open **Plugins → Store → Details → Publisher verification** on a signed widget. RustBar checks the catalog signature, the publisher identity, the authorized revision range and the downloaded file. The circular pattern visualizes the 256 bits of the public key fingerprint. Compare the full SHA-256 text with a trusted source. The second digest identifies the widget bytes. Permissions are a separate step. See [catalog trust](PLUGINS.md#catalog-trust).

## Widget details

![The signed Load meter widget before permission review](docs/screenshots/store-details.png)

Choose **Plugins → Store → Details** to see a widget before installing it. The 20 bundled catalog entries include English board screenshots and notes for the exact signed content. Different builds and other publishers show a fallback when no matching preview is available. The source link opens the repository on its current main branch. Check the SHA-256 on the permission screen to identify the downloaded bytes.

**Review permissions** is a separate step. Viewing a listing does not grant access or execute the downloaded widget.

## Boards

### Daily collection

Open **Plugins → Store** to browse the eleven new entries offline. Choose **Details**
to review an English preview, data use, source and signature. **Open in RustBar**
opens one of six boards or two existing panels. **Refresh** loads all 20 entries
from the [official catalog](examples/catalog.json).

![Daily collection in the offline store](docs/screenshots/collection.png)

![Markets data disclosure and verified publisher](docs/screenshots/collection-details.png)

The three [Rust SDK recipes](sdk/README.md#daily-collection-recipes) run in the
WebAssembly sandbox after explicit approval. See the [collection guide](docs/DAILY-COLLECTION.md)
for data flows, compatibility and offline behavior.

### Markets

Open **Boards → Markets**. Click a symbol to cycle through eight choices per
list. Choose the base currency separately. Each card has its own **Refresh**
button. Watchlists are saved locally and shared across boards. Changing a
symbol clears that card's previous quotes.

![Markets board showing illustrative prices and local exchange schedules](docs/screenshots/markets.png)

- **Exchange rates** shows three [Frankfurter](https://frankfurter.dev/) reference rates per unit of the selected base. Each row includes the provider date.
- **Crypto watchlist** shows three USD last trades from [Coinbase Exchange](https://docs.cdp.coinbase.com/api-reference/exchange-api/rest-api/products/get-product-ticker) with UTC month, day and time.
- **Market hours** uses the system clock and exchange time zones. The white mark shows the current half hour. Colored segments show scheduled core sessions. The panel accounts for weekends, daylight saving time, [NYSE holidays and early closes](https://www.nyse.com/markets/hours-calendars), the [Tokyo lunch break](https://www.jpx.co.jp/english/equities/trading/domestic/01.html) and [JPX holidays](https://www.jpx.co.jp/english/corporate/about-jpx/calendar/index.html). Holiday exceptions cover 2027. Other years show regular weekday hours only. The schedule cannot detect trading halts.

Refresh sends only the selected currency codes or coin pairs to the
corresponding provider, which also sees your network address. No account
is required. Prices remain in memory. A failed request shows **Unavailable**.
Crypto snapshots older than 15 minutes and reference dates older than four
days are marked **Stale**. The screenshot uses sample values.

### Reminders

Open **Boards → Reminders** or add Water, Breaks and Quiet hours individually.
Both timers start disabled. Choose 5–180 minutes in five-minute steps, switch
on either timer and use **Reset timer** to start its interval again. Leaving
the board keeps reminders running while RustBar is open.

![Water and break countdowns above a 24-hour local schedule](docs/screenshots/reminders.png)

The white marker shows local time. Violet marks quiet hours and gold marks
active hours. Adjust the boundaries in half-hour steps. The default quiet
period runs from 22:00 to 08:00. Equal boundaries disable that period.
Quiet hours affect these reminders only. Focus sessions and notification
center quiet mode also pause both timers. A full interval starts when the
pause ends. Simultaneous reminders share one RustBar notification.

Settings stay on this device. Countdown state resets on restart. Exporting
a board includes the layout without enabling alerts on the receiving device.

### Utilities

Open **Boards → Tools** to put three utilities on one board. You can also add them individually.

![Utilities board with a marathon distance in miles and a writing sample](docs/screenshots/utilities.png)

- **Unit converter** — Pick a unit to browse nine categories. Edit the input, swap directions with the center button or copy the result. Both decimal points and commas work.
- **Word counter** — Type or explicitly paste up to 64 KiB of text. Press Ctrl+Enter to finish. Counts cover Unicode words, grapheme clusters, lines and reading time at 200 words per minute. Leaving the board clears the text. Board files never include it.
- **Keep Awake** — Choose a preset or enter 1–720 minutes. Start keeps the system awake during idle time. Enable **Keep display on** separately if needed. The timer continues when you leave the board. Click the dock countdown or **Stop** to end it early. Expiry and app exit release the request without changing your power plan.

![Running countdown with local end time, remaining minutes and stop control](docs/screenshots/awake.png)

### World Time

![World Time showing four clocks, an elapsed-year calendar and a shared two-hour window](docs/screenshots/world.png)

Open **Boards → World** or choose the globe icon. **World clocks**, **Shared hours** and **Year progress** are also available individually under **Add widget**.

- **World clocks** keeps the Windows time zone first and supports up to five additional locations. Open [Cities](docs/screenshots/zones.png) and type a city or IANA time zone name. The picker shows up to 60 matches. A plus or minus day indicator identifies a different date from home. Locations stay in local settings and are omitted from board exports.
- **Shared hours** applies the Planner work schedule in each location's own wall time. Use the pencil to edit that shared schedule, including weekdays and overnight shifts. The green band shows the selected intersection. The right edge shows the corresponding local hours for each city. The white marker follows the current instant. Click the time range to cycle through split windows, browse seven days back or fourteen ahead, and click the date to return to today. Calculations walk the actual minutes between local midnights, including short and long daylight-saving days.
- **Year progress** uses the elapsed fraction between local New Year boundaries. Each square represents one calendar day, with today highlighted in gold. Days left excludes today.

The clocks use local time zone data. No location service, network lookup or calendar account is required.

### Daily Planner

![Daily Planner with fictional habits, priorities, shift progress and renewals](docs/screenshots/planner.png)

Open **Boards → Planner** to create the two-column board or reopen a matching layout. On smaller windows choose the calendar icon. Each widget is also available individually under **Add widget**. The widgets share local records across boards.

- **Habits** supports up to 12 habits. Select the name to edit it. Check or uncheck any of the past seven days including today. A streak through yesterday remains active until today ends.
- **Daily three** keeps three priorities per local date. Use the arrows to revisit the previous 29 days and select the date to return to today. Select a row to edit it or the circle to toggle completion. Changing a task resets its checkmark.
- **Workday** shows local wall-clock progress. Use the pencil to set start and end times and active weekdays. Overnight shifts belong to the day they start.
- **Bills & renewals** lists unpaid, overdue and upcoming entries through 30 days from today. **View all** includes future and paid items. Select a row to [edit its date, optional amount and frequency](docs/screenshots/bill-editor.png). The checkmark marks a one-time bill paid or advances one monthly or yearly occurrence. A short month uses its last valid day and retains the original renewal day for later months.

Use Tab or Shift+Tab to change fields, Enter to save and Escape to cancel. The mint undo arrow restores the last planner change in this session. The planner stores up to 100 bills and renewals. It does not initiate payments or connect to financial accounts. Amounts are display text. Records are saved in plain text in the local settings and may be present in recovery copies. Exported board layouts omit these records. Removing a widget does not delete its data.

### System Pulse

![Four system widgets with synthetic data and a documentation-only IP address](docs/screenshots/pulse.png)

Open **Boards → Pulse** to create the two-column preset or reopen a matching layout. On narrower windows use the chart icon. You can also add any of these four built-in widgets separately. Layout exports contain widget identifiers and sizes. They never include readings or permission to contact a service.

- **CPU cores** shows load per logical processor using Windows performance counters. The grid pages through groups of 32. Each cell represents a percentage over a short sampling window.
- **Top memory** groups readable working sets by executable name and ranks the first four groups. Shared pages may appear several times. Numbers can differ from private memory in Task Manager.
- **Latency** starts only when you choose **Run 12 checks**. It measures HTTPS time to first byte at www.gstatic.com/generate_204, including connection setup. Each request has a six-second timeout and the next starts at least three seconds later. The average excludes failed requests. **Stop** cancels future checks and discards the pending result.
- **Public IP** sends one HTTPS request to [ipify](https://www.ipify.org/) when you choose **Look up IP**. Select **Reveal** to show the address. It starts masked and is discarded on refresh after 30 seconds or when leaving the board. **Clear** discards it immediately.

The network widgets are idle until activated. Each service can see the public address of your connection. The widgets keep results in memory only. They do not send application names, memory data or CPU readings.

![Import preview with a renamed copy and one unavailable widget](docs/screenshots/import.png)

Choose **Export** on the current board to save a new `.rustbar-board` file under `%LOCALAPPDATA%\RustBar\Boards` and open the export folder. Drop one of these files on **Boards** to review widget placement, missing references and the proposed name. **Import copy** adds a new board. Cancel or press Escape to leave the layout unchanged.

Layout files contain the name, columns, widget identifiers and widths. They exclude personal tasks, plugin code and permissions. Missing widgets remain as references and can be replaced in the editor. Files larger than 64 KiB, unsupported versions and malformed layouts are rejected.

**Layout → Restore** first matches open windows from this session, then matches remaining slots by executable. If a known display disappears, its windows move to the primary work area. The result reports matched and unmatched slots. Window handles and process IDs are never written to the layout.

Select Boards in the dashboard or launch with `--boards`. Studio and Monitor are starting layouts. Create up to 12 named boards with up to 18 cards each. Existing six-card boards keep their order. Use the arrows or Left and Right keys to change pages. Select a board title to rename it. Enter saves and Escape cancels. Deleting a page requires a second click.

- Choose two or three columns. Narrow panels automatically use fewer columns. Click the width indicator on a card to cycle its span. Cards wrap in reading order.
- Choose **Add widget** to append a card, or select free space in a row to insert one there. Use × to remove a card and **Undo** to reverse the latest layout edit.
- Drag a card by its heading onto another card to exchange their positions and widths. Drag a pinned executable over a different pin to swap their dock order.
- Use the three dots to choose from 30 built-in widgets or local data plugins. The [plugin guide](PLUGINS.md) includes the JSON protocol and a live system drive example.
- The Tasks widget stores a shared checklist. Choose Add task, type a title and press Enter. Clicking a task removes it.
- Layout saves one shared snapshot of visible, non-minimized desktop windows. Restore matches open windows by executable path and occurrence, then scales their rectangles to the available work areas. Multiple windows of the same app may change order. Missing apps are skipped. Restore affects real windows across displays.
- A recent activity update takes over the status area for eight seconds. After that the dock prioritizes the focus timer, active playback, the pinned data plugin and CPU usage in that order.

Open **Plugins** with `--plugins` or search for `/plugins` in the launcher. Choose **Store → Connect** to search the signed official catalog and review downloads. Enable **Auto-update** for six-hour checks on verified store installs. Updated WebAssembly widgets require approval before execution. Install a local widget, add it to a board or pin it to the dock. Drop `examples/plugins/load-meter.wasm` onto Plugins to try a WebAssembly widget. The permission screen shows the source, data inputs and SHA-256 digest. Disable the widget to revoke approval. See [the plugin guide](PLUGINS.md) for the bundled widgets and custom data sources.

### Themes, recovery and development

**Plugins → Themes** offers a signed collection with previews, favorites and appearance undo. **Plugins → Versions** lists saved builds for verified store installs. Restoring a build pauses its updates and requires renewed approval for executable widgets. See [the plugin guide](PLUGINS.md) and [the Rust SDK](sdk/README.md) for details.

## Optional taskbar mode

Choose **Customize → Use as taskbar** or launch with --taskbar. All tray providers use the bounds of a supported primary bottom taskbar when present. Without a compatible taskbar, RustBar places a strip 52 logical pixels high at the bottom of the work area. RustBar keeps the current layout mode during a shell restart. Secondary monitors keep their current bars. Use **Restore Windows taskbar**, launch with --restore from the same installation, or quit RustBar to return to floating mode. RustBar does not replace the configured Windows shell.

## Independent notification area

New profiles use **Automatic**. Select **System tray → Automatic** to change a saved Direct or Local preference. Use --auto for a one-run override. The older --bridge flag remains an alias. When the tray owner changes, RustBar invalidates pending scans and retains direct clients. Explorer retains ownership of its existing registrations.

- **No existing shell tray at startup.** RustBar creates its own Windows tray host and accepts standard Shell_NotifyIcon registrations. It stores icons, tooltips, visibility, notification versions and callback identifiers in memory. It routes clicks to the owning window and retires dead clients. This mode does not need Explorer, UI Automation or DWM thumbnail crops for tray items.
- **Explorer already running.** RustBar keeps a private RustBar_TrayHost endpoint for direct clients and mirrors accessible Explorer controls in Automatic mode. A sample is included in [examples/direct_client.rs](examples/direct_client.rs). While RustBar is running in this mode, run `cargo run --release --example direct_client` from the source checkout or launch `examples\direct_client.exe` from the portable package.
- **Display area.** In independent mode, `--taskbar` covers the primary Windows bar when present and falls back to the bottom of the primary work area. It leaves the system work area unchanged. RustBar does not stop Explorer, modify the Windows shell registry or install a system-wide hook.
- **Compatibility.** The transport uses Windows-specific, undocumented notification packet layouts. The tested paths include add, modify, delete, hide, show, version 4, basic balloon text and callback dispatch. Full legacy shell services, appbar negotiation, every balloon event and icon rectangle queries are outside this implementation. See [TRAY.md](TRAY.md).

Select **Local** or launch with --local-tray to combine direct clients with cached overflow images without polling Explorer. **Direct** skips both Explorer discovery and the icon cache. On a desktop without a shell tray the native host also listens on the private endpoint. Both endpoints share the same registration table.

Use the arrow next to a direct icon to move it to Overflow or return it to the dock pool. This lasts for the current registration. Right-clicking that icon still uses its original application callback in every mode.

Click the floating dock chevron or run --quick-tray for a compact grid of twelve icons per page. Select a source count to filter, type to search, use the arrows to change pages, or expand the panel to manage pins and providers. The compact view includes audio, power and connectivity controls. Volume changes only when you use a control.

### Standard Windows clients

When RustBar owns a vacant Windows tray endpoint it announces creation using the [Windows taskbar creation message](https://learn.microsoft.com/en-us/windows/win32/shell/taskbar#taskbar-creation-notification). An existing application can re-register through Shell_NotifyIcon without using a RustBar integration. For one minute after acquiring the endpoint, RustBar can also accept a complete icon refresh from a running application. A partial update or historical image is insufficient. Neither technique takes records from an active Explorer process. Applications that remain silent must register again before RustBar can host them.

Select a source in the tray header to filter its icons. The center count includes cached entries. The strands show relative source sizes and respect the motion preference. **On dock** lists eligible icons before the width limit is applied.

The tray header identifies the current host and separates native entries, live Explorer controls and cached images. When RustBar is the host, Registered counts visible standard registrations and Recovered counts the subset rebuilt from complete refreshes.

### Cooperating applications

Applications can move an existing icon they own from Windows to RustBar with the [registration client](client/registration.rs). The [handoff example](examples/handoff.rs) registers a Windows icon, follows the RustBar host and restores the Windows icon on return. Run examples\handoff.exe while RustBar and Explorer are both open. The example uses its own temporary icon for 14 seconds. See [the ownership and recovery guide](TRAY.md#cooperative-handoff) for details. Other applications keep their registrations and remain available through Automatic mode where Windows exposes them.

## Arrange the tray

Open the icon strip on Home, choose **System tray → Arrange**, or run --arrange-tray. Drag an icon by its handle or use its row buttons. The header previews the first dock slots at the current width. Placement does not change Windows settings.

- **Pinned** puts a label first. Use the up arrow to move an existing pin to the front. Up to 12 labels can be pinned.
- **Automatic** clears the pin and makes the icon eligible for the remaining slots.
- **Off dock** hides the icon from the dock while keeping it accessible in RustBar. Direct clients use the current registration's overflow state. Explorer-backed visibility and pin order are stored locally by label. Icons with identical labels can share these preferences.

Press Escape to return to the tray. Unverified cached shortcuts stay out of this editor in Automatic mode. Stale drags are discarded if the provider or source identity changes.

## Tray inspector

Open System tray and select **Verify hidden** in Automatic mode, or run --verify-tray. The inspector temporarily opens the Windows overflow surface if needed. It waits for the same set of controls twice and checks each candidate against the current Windows icon location. It never clicks an application icon. The radar counts unique matches among the visible overflow controls. **Unmatched** explains why a saved record could not be tied to a control. Select **Check again** to refresh or Escape to go back.

In Automatic mode the **Live** and **Overflow** views and the dock omit unverified cache entries. **Cached** keeps them accessible. Local mode keeps its offline shortcuts. Use the arrow on a live Explorer entry to exclude its label from this dock or bring it back. Pinning restores a hidden label. This preference is local to RustBar and can affect multiple icons sharing the label. Windows tray settings remain unchanged.

## Automatic tray

With Explorer running, **Automatic** combines existing Windows controls with direct registrations by default, even while the dashboard is closed. Switching modes retains direct clients. RustBar displays live DWM crops of the primary notification area and any open overflow surface. Windows UI Automation provides the control identities and actions. Open **System tray** from the navigation rail or the dock chevron. Click to invoke, right-click for the context menu and use the pin to prioritize an item. The panel pages through available controls in groups of twelve. Filter by source or pinned status, type to search tooltips and press Escape to clear. Left and Right change pages. A floating dock prioritizes favorites and fills spare slots with live controls, up to five on wide displays. Taskbar mode shows up to 32 entries depending on available width. Pin labels are saved locally.

Use **Overflow** to see hidden controls and cached icons. Automatic mode checks Windows icon identifiers against Shell_NotifyIconGetRect. Multiple verified registrations from one executable can appear separately. **Windows verified** means that Windows resolved the registration on the last scan. Windows still owns it and the image may be cached. Left-click or right-click requests the original action after RustBar matches the current icon location to one live overflow control twice. Windows may briefly show the overflow. If there is no verified location, left-click can focus an existing window and right-click can use an exact unique tooltip. Local mode uses window shortcuts only. RustBar never starts an executable from a cached path.

Explorer retains ownership of its registrations. Providers that do not expose an invoke pattern, closed overflow windows, apps with inaccessible context menus and secondary notification areas can require the native taskbar. Use **Restore Windows taskbar** if needed.

## Desktop workflow

- **Windows** lists five windows per page. Type to filter by title or application. Left and Right change pages. Enter activates the first result on the current page. Escape clears a query or closes the panel.
- **Window management** uses DWM thumbnails. Hover over a window row or a running app icon while Windows is open. Click the preview to switch. Snap left, Fill and Snap right move the selected window to the chosen display. Fill uses the display work area. Clicking the active task minimizes it.
- **Pins** keep up to six desktop executables on the dock. Use the pin beside a window title. Select a pinned icon to switch to an existing window or start the executable. Remove a pin in Customize. Pins store executable paths without launch arguments.
- **Launcher** indexes local Start menu shortcuts for the current user and all users at startup. Type one or more words and press Enter to open the selected match. Quick access includes Shelf, Task Manager and Windows settings.
- **Focus** supports 15, 25 and 50 minute sessions, pause, resume and reset. Changing duration resets the session. The dock shows the countdown while the dashboard is closed.
- **Media** reads the current Windows media session. Cover art, a cover-derived accent, elapsed time, duration, ten-second seeks, previous, play or pause and next depend on the active player. RustBar does not provide audio content.
- **Activity** retains the last 24 media changes, completed focus sessions and relevant errors in memory. An unread event takes priority in the dock status area. Select Activity in Glance to read it. Use **Read notifications** to request a Windows notification snapshot. Open the source application with the arrow or dismiss a notification with ×. Windows controls permission. Use **Find replies** for interactive Windows controls.
- **System** shows CPU usage over the last 40 samples and current physical memory usage. Sampling runs roughly once per second.

## Reply from RustBar

1. Open **Activity → Find replies**. RustBar briefly opens Windows Notification Center with Win+N and inspects visible notification cards. This can temporarily move focus. No background scan of messages runs.
2. Use **All**, **WhatsApp** or **Telegram** to filter the results by notification source. Counts show candidates before validation. Select **Reply** on a candidate. RustBar locates that card again, expands it if needed and checks for a writable reply field with an English or Turkish send action. A card listed in Notification Center may not support replies.
3. Review the recipient and text, type or paste a single-line draft up to 1,000 characters, then click **Send**. Escape cancels. Enter never sends. RustBar checks for a unique matching card and an unchanged field before invoking the native action. An existing, different draft is preserved.
4. **Send invoked** means the native control was invoked. Only the source app can confirm network delivery. Check the conversation before retrying.

This workflow uses the visible Windows UI. It is separate from the optional packaged notification listener. Hidden or withdrawn cards, changes to UI Automation labels, different languages, focus restrictions and ambiguous matches can block it. Drafts and notification text are not saved to settings. Leaving the view clears the active list and draft. Opt-in session history remains in memory.

### Personal chat checks

Use --test-chats to open Activity and run a single check at startup. The two panels distinguish missing cards, missing markers, duplicates and labels that do not match a self-chat. Counts refer to visible notification candidates. A match still requires a reply-field check and manual review. Windows notification history counts use existing listener access only. They are based on app labels and do not read message bodies or authorize a reply. Unavailable means the history query could not run.

With history access available, **Wait 60 seconds** checks the two applications' notification IDs every two seconds while this screen is open. It runs one visible-card scan on a new ID or at timeout. Leaving the screen or choosing Cancel stops the wait. Windows may reuse an ID or suppress a self-message entirely. Waiting never sends a reply.

Use **Activity → Test chats** with an incoming notification containing the exact message “RustBar test”. The filter accepts a single matching marker per application under recognized English or Turkish WhatsApp self-chat and Telegram Saved Messages labels. The Windows timestamp remains part of the card identity and is excluded from the conversation title. Names alone cannot prove ownership. Inspect the recipient in the normal reply editor before sending the prepared draft. No test scan sends anything. Some apps suppress notifications for self-messages or use their own popups. A missing notification leaves the test unverified.

## Personalization

Open **Customize → Surface → Material studio** or start with `--materials`. Select Frosted Glass, Liquid Glass, Crystal or Smoked Glass to enable the optics controls. Each choice takes effect immediately. Mica, Acrylic and Solid retain their saved indices.

![Strong refraction and a clear Coast scene in Material studio](docs/screenshots/glass-clear.png)

| Control | Effect |
| --- | --- |
| Refraction | Off keeps straight lines. Soft and Strong bend the scene through the curved bevel. |
| Blur | Clear, Soft and Deep change the filter radius independently of the color and opacity. |
| Tint | Fixed uses the material palette. Adaptive samples the active landscape and updates the highlight swatch. |
| Opacity | Low, Regular and High control the backing and the amount of visible scene detail. |
| Edge and Prism | Change highlight width and split color channels near the rim. Turn Motion off for stationary lighting. |

The scene selector changes the active RustBar landscape and its palette. Selecting a built-in scene replaces a custom wallpaper selection. The original file stays on disk. Use Studio to select it again. The lens samples the RustBar landscape, including a custom image, without capturing other windows. A background task prepares textures when settings or the source change. Moving the pointer reuses these textures.

When Windows transparency is disabled, the floating dock and panel use a solid base. The studio sample remains available. Full taskbar mode keeps its opaque strip. The Coast screenshot above uses the transparency-enabled test fixture. The preview below shows the fallback.

![Soft refraction on Twilight with Windows transparency disabled](docs/screenshots/materials.png)

<img align="right" width="270" src="docs/screenshots/media.png" alt="Vinyl player with sample artwork and output visualization">

Open **Glance → Media** to choose Vinyl, Halo or Horizon. Browse **Plugins → Themes** to preview a different landscape and accent palette.

Open **Customize** to choose Violet, Lagoon, Ember, Metro, Beacon or Orbit, switch between Mica, Acrylic and Solid, disable motion, change the display or edge and toggle individual widgets. Display cycles through connected monitors. One dock is active at a time. Windows from every monitor appear in the same list.

English is the default. Turkish is available in **Customize → Language**. Preferences, pins, locally hidden tray labels, board definitions, checklist text, project and wallpaper paths, shelf references and layout paths and rectangles are stored in `%LOCALAPPDATA%\RustBar\settings.json`. Activity, window titles, previews and focus sessions are not persisted by RustBar. Close the app before editing the file.

RustBar stores a hash of the Windows monitor interface for each display. On first launch with older settings, attach the displays in their original order so RustBar can associate the existing per-screen preferences. If an interface is missing or ambiguous, the dock falls back to the primary display and retains known assignments for reconnection. A driver or port change that supplies a new interface can require reassignment.

A valid previous configuration is kept in `settings.good.json` next to the main file. A damaged main file is copied byte for byte to `settings.damaged-*` before repair. If a valid backup is unavailable, RustBar checks for a complete staged write before using defaults. Keep these copies private because they can contain the same local paths and task text as the original settings.

<br clear="right">

## Build and test

Use Windows x64 with Visual Studio C++ Build Tools, a Windows SDK and rustup. The repository pins Rust 1.101.0. Cargo.lock records the resolved dependencies.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
.\target\release\rustbar.exe --panel
```

Run `.\packaging\portable.ps1` to build one portable ZIP and its SHA-256 file. See [Release workflow](docs/RELEASING.md) for patch versioning and tag checks. The same executable supports all tray modes.

## Windows notification access

The portable executable does not carry package identity. The optional MSIX manifest declares the Windows userNotificationListener capability. Run `.\packaging\build.ps1` after compiling the release executable with the Windows SDK installed.

This produces an unsigned package. Installation requires appropriate signing and trust for the manifest publisher. No certificate, trust policy or notification permission is installed by the build script. Access must be granted by the user. Source app activation depends on support for its Windows app identity.

## Optional integration tests

Run the following separately in an interactive Windows desktop session. Ordinary tests skip desktop fixtures and real model sessions.

```powershell
cargo test --release --locked explorer_menu_fixture -- --ignored --nocapture
cargo test --release --locked verify_remaining -- --ignored --nocapture
cargo test --release --locked closed_inventory -- --ignored --nocapture
cargo test --release --locked real_explorer_merge -- --ignored --nocapture
cargo test --release --locked tray_inventory -- --ignored --nocapture
cargo test --release --locked native_shell_cycle -- --ignored --nocapture
cargo test --release --locked shortcut_inventory -- --ignored --nocapture
cargo test --release --locked output_meter -- --ignored --nocapture
cargo test --release --locked six_window_previews -- --ignored --nocapture
cargo test --release --locked island_region -- --ignored --nocapture
# Read-only checks of already-open meeting clients. Set RUSTBAR_REQUIRED_CLIENTS=Teams,Discord to require both live toolbars.
cargo test --release --locked meeting::real_clients -- --ignored --exact --nocapture
# Includes temporary desktop and window fixtures. Requires two desktops.
cargo test --release --locked desks::tests -- --ignored --nocapture --test-threads=1
cargo test --release --locked signals::read_signals -- --ignored --exact --nocapture
# Requires a real connection change within 120 seconds
cargo test --release --locked signals::bluetooth_watch -- --ignored --exact --nocapture
# PowerShell 7, isolated local toolbar and a temporary 128 MiB Shell copy
.\packaging\test-meeting.ps1
python scripts/measure-isolated.py --mode meetings
cargo test --locked --release desktop::restore_duplicate_instances_after_disconnect -- --ignored --exact
.\packaging\test-copy.ps1
cargo test --release --locked auto_hide_region -- --ignored --nocapture
cargo test --release --locked parallel_tray_desktops -- --ignored --nocapture
cargo test --release --locked event_discovery -- --ignored --nocapture
cargo test --release --locked guid_mirror_lifecycle -- --ignored --nocapture
cargo test --release --locked secondary_appbar_routing -- --ignored --nocapture
cargo test --release --locked messaging_preflight -- --ignored --nocapture
cargo test --release --locked wait_for_both_messengers -- --ignored --nocapture
.\packaging\test-reply.ps1
.\packaging\test-toast.ps1
cargo test --release --locked native_power_snapshot -- --ignored --nocapture
cargo test --release --locked current_user_bits -- --ignored --nocapture
cargo test --release --locked loopback_progress -- --ignored --nocapture
cargo test --release --locked interactive_startup -- --ignored --nocapture
cargo test --release --locked console::live_agents::codex -- --ignored --nocapture
cargo test --release --locked console::live_agents::claude -- --ignored --nocapture
```

The BITS tests use disposable test jobs. The loopback check serves generated bytes on localhost and cancels its own job after verifying progress. The native tray test creates a disposable Windows desktop, leaves the current desktop visible and verifies a second client process. The messaging preflight only looks for an exact “RustBar test” marker under recognized self-chat labels. It does not send anything. Zero matches means no live messaging test was possible. Run **cargo test --release --locked require_both_reply_controls -- --ignored --nocapture** to fail the check unless both live reply fields are available. This does not verify delivery. The local fixture checks stale-target and empty-text rejection. Use the -KeepCenterOpen switch with packaging/test-toast.ps1 to exercise an already-open Notification Center. The toast fixture temporarily registers a unique per-user test AppUserModelID, posts a silent Windows notification and checks the exact reply in a local callback. It only targets its own unique marker. It removes its registration on exit. The two live model tests each use the installed CLI, existing sign-in and model quota for one synthetic request in a temporary directory. They do not submit project files. The interactive startup test opens the actual CLIs without answering trust prompts.

## Source map

| File | Responsibility |
| --- | --- |
| src/boards.rs and src/view/board.rs | Board data, drag handling, editing, plugin discovery and validation |
| src/console.rs | ConPTY and VT screen parsing |
| src/integrations.rs | Windows clipboard history and notification listener |
| src/workbench.rs and src/view/studio.rs | Workspace state, dashboard, shell, shelf, Git tools and theme controls |
| src/services.rs | Opt-in HTTPS feeds and JSON field mapping |
| src/meter.rs | Windows output peak sampling and decay |
| src/view/motion.rs | Media visualizer and animated notification surface |
| src/view/launch.rs | Keyboard selection, result grid and shortcut previews |
| src/view/inspector.rs | Overflow coverage, matched controls and unresolved records |
| src/view/pocket.rs | Compact tray grid, source filters and quick controls |
| src/view/arrange.rs | Tray layout, drag targets and dock preview |
| src/dynamics.rs | Spring motion, dock lens and activity selection |
| src/downloads.rs | Current-user BITS and partial file monitoring |
| src/view/live.rs | Concurrent activities, transfer details, battery gauge and agent sessions |
| src/view/prism.rs | Interactive lighting, window previews and expanded Island controls |
| src/desks.rs and src/view/desks.rs | Virtual desktop actions and window drop targets |
| src/meeting.rs and src/view/meeting.rs | Call toolbar discovery, target validation, confirmation and Island controls |
| src/signals.rs | Read-only device indications and background sampling |
| src/view/island.rs | Compact media, focus, system and activity controls |
| src/view/turntable.rs | Vinyl rendering, reactive ribbons and interactive playback timeline |
| src/view/glance.rs | Compact media, focus, calendar, task and audio controls |
| src/overflow.rs | Read-only overflow images and running executable matching |
| src/tray_catalog.rs | Automatic discovery results, ordering and stale scan rejection |
| client/registration.rs | Cooperative ownership handoff for a caller-owned Windows tray icon |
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

Fullscreen detection depends on the foreground window reporting its client bounds. Borderless windows covering every pixel qualify, even outside a game or video. The dashboard is designed for at least 1100 × 680 logical pixels. Narrower displays use an icon rail and may clip controls. Windows may block activation, resizing or previews of protected, minimized or elevated windows. Some packaged apps expose a shared executable and may not reopen correctly from an executable pin. The tray icon controls RustBar only. Visual effects depend on Windows composition and transparency settings. The portable executable is unsigned.

### Isolated crash recovery

Build the release executable first. The following test creates a private, noninteractive Win32 desktop and a substitute taskbar window. It launches a separate RustBar instance with temporary profile directories, checks its taskbar bounds, forcibly stops only that child and tests visibility repair. The test never switches the input desktop or terminates Explorer.

```powershell
cargo build --release --locked
cargo test --release --locked native_tray::tests::isolated_taskbar_crash -- --ignored --exact --nocapture
```

The Windows workflow runs the default suite and the SDK and package checks. Run account, hardware and desktop tests individually when their prerequisites are available.

For a combined settings and widget recovery check, run `./scripts/test-recovery.ps1` in PowerShell 7 after building. It uses two starts and a new temporary profile. For English GPUI screenshots, run `./scripts/preview.ps1`. It checks deferred delivery during an overlapping UI callback, then saves PNGs in `target/previews`. The visual suite and idle benchmark each require their own dock instance.
