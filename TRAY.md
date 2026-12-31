# RustBar native tray

## One host, automatic discovery

All tray modes ship in one executable. The private endpoint stays alive across mode changes. Automatic mode follows the Windows tray when present and routes visible controls to their existing owner. The Windows notification reply editor separately needs a visible notification with a writable reply control.

When an existing shell tray disappears, RustBar discards its controls and pending scans. A six-second grace period allows the shell to restart. If both the shell window and tray remain absent, RustBar claims the vacant standard endpoint and broadcasts TaskbarCreated so clients can register again. When a different tray owner appears, RustBar releases its own standard endpoint and keeps the private registry. This does not transfer existing registrations, stop Explorer or change the Windows shell setting.

## Recovering existing applications without a custom client

RustBar only activates the standard registration receiver on a desktop with no competing tray or shell. The [TaskbarCreated message](https://learn.microsoft.com/en-us/windows/win32/shell/taskbar#taskbar-creation-notification) lets ordinary clients add their icons again. This works for applications that implement the Windows restart convention.

For the first 60 seconds after activation, the standard receiver can also rebuild an unknown registration from a complete NIM_MODIFY. It requires a live owner window, a valid callback, a readable icon and a nonempty tooltip in the same request. Until the application negotiates a version, callbacks use the legacy convention. A subsequent NIM_ADD confirms the entry without creating a duplicate. Deleted identities cannot be recreated by updates during that recovery window. The private direct-client endpoint never infers a registration from NIM_MODIFY.

When another shell tray returns, RustBar retires entries from the standard receiver and preserves private registrations. Neither the cache nor the accessibility tree provides the original callback address for arbitrary applications. A running Explorer retains its own records.

## Parallel desktop experiment

The ignored parallel_tray_desktops test creates a separate [Windows desktop](https://learn.microsoft.com/en-us/windows/win32/winstation/desktops) without switching the interactive display. A standard Shell_NotifyIcon client registers there while Explorer continues to run on the original desktop. Another disposable icon registers and updates on the original desktop. The test samples RustBar's registry before the interactive icon is removed, checks callback delivery on the isolated desktop and checks the interactive taskbar handle. The second receiver hosts only its own desktop's icon. No production mode creates a second desktop.

## Event-driven discovery

Automatic mode subscribes to changes under the current user's NotifyIconSettings key with [RegNotifyChangeKeyValue](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-regnotifychangekeyvalue). The watcher only reads the metadata. It signals that an inventory may be stale. RustBar checks the event without blocking, rearms it, and requests a fresh inventory on the worker. Repeated changes are coalesced for two seconds. A failed subscription is retried after 30 seconds. Regular discovery continues when a signal is missed or Windows does not publish an update.

The ignored event_discovery test registers a temporary icon with a new GUID using only Shell_NotifyIcon. After a signal, the test looks for that exact GUID and checks its Windows location before removing the icon. The reported time measures the first metadata signal, which can include unrelated changes. Windows retains the registration. The signal provides no ownership transfer or callback data.

## Testing GUID continuity

The ignored guid_mirror_lifecycle test creates its own fresh GUID, registers a disposable icon through Windows and stores a separate copy in the private registry. On the tested Windows desktop the private copy received neither the Windows update nor the deletion. The test removes its own icon and verifies loss of the Shell location. Production builds never create such duplicates.

Automatic mode rechecks the previous live identifiers on each tray poll between full inventory scans. A missing location or a window that changed process triggers a fresh inventory on the worker. Local mode does not poll Windows icon locations.

## Secondary appbar experiment

The ignored test secondary_appbar_routing creates an ordinary disposable icon, registers the private receiver with ABM_NEW without requesting screen space, then updates and re-adds the icon. It checks the original taskbar handle, the Shell location and the private registration count before removing the fixture and appbar. On the tested Windows desktop the private receiver got zero registrations. Appbar registration is confined to this test.

## Choosing a provider

RustBar can own the notification area on a desktop without an existing Windows tray. It creates a hidden native message window on the same thread as the dashboard and maintains its own registration table. The dashboard renders copied icons directly from that table. Windows Explorer is not needed for this path.

With Explorer running, RustBar starts a private endpoint and automatically discovers controls from the primary notification area and any open overflow window. **Automatic tray** combines both sources and preserves their event routes. RustBar refreshes the list while the dashboard is closed. Explorer continues to own standard registrations. Controls in a closed overflow window may be unavailable.

Choose **Direct** or launch with `rustbar.exe --standalone --tray` to show direct clients only. Choose **Automatic** or use `--auto --tray` to include Explorer again. Direct clients stay registered across switches. RustBar discards results from any scan started before a switch.

RustBar deduplicates Explorer controls by runtime identity. A unique nonempty tooltip shared by one direct registration and one Explorer control favors the direct registration. Ambiguous names retain separate controls. Pins use the first line of the tooltip and can therefore affect multiple controls with the same label.

## Closed overflow

**Automatic** queries accessible controls even when the overflow window is hidden. Windows can discard those controls on close. **Local** skips UI Automation and thumbnail capture for the tray. Launch with --local-tray --tray to use that mode. Both modes also perform a read-only scan of HKCU\Control Panel\NotifyIconSettings on a worker. This Windows implementation detail can vary between systems.

Only running executable paths with an unpromoted record qualify. Offline shortcuts require a bounded PNG snapshot. A uniquely resolved live registration can use a generic icon if Windows has no usable image. Automatic mode retains separate registrations when Windows resolves distinct identities. Unverified records are limited to one shortcut per executable path and are suppressed when the same path has a verified registration. The image is historical and can outlast an actual registration. Clicking a cached entry rechecks the process path and window owner before focusing an existing task. A background-only process may have no window. The image carries no callback address and RustBar never synthesizes one. Switching providers drops cached icons and invalidates pending scans. Use **Direct** to disable snapshot discovery.

### Verifying coverage

The on-demand inspector compares a fresh set of candidate records with visible controls on the Windows overflow surface. It waits for two consecutive matching control inventories. If Windows does not expose a stable surface the check reports unavailable. An identifier must resolve to a rectangle wholly inside the surface. The rectangle center must identify exactly one control, and that control must match exactly one record. App names and tooltips are hints only. The comparison never invokes the icons. When the check opened the overflow it attempts to close it afterwards.

The denominator counts visible, accessible overflow controls at inspection time. It excludes historical cache entries, the primary bar, and controls that Windows does not expose. An unresolved ID or GUID is inconclusive. A background process can keep running after removing its icon. A cached image cannot establish ownership, activation support or current presence. Running the test process can itself make a historical test-client record eligible for inspection.

The report stays in memory. The command-line integration check prints executable stems and reason labels for unmatched records, without full paths, tooltips or messages.

### Original application menus

Automatic mode reads GUIDs or window/ID pairs and checks them with [Shell_NotifyIconGetRect](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyicongetrect). For window-based icons, only windows of a process with the matching executable path are candidates. A location can be unavailable or shared while the flyout is closed. RustBar does not click a screen coordinate. It opens the overflow if necessary, resolves the rectangle inside the visible surface, checks for a unique matching accessibility control twice and invokes the control by runtime identity. Ambiguous results are rejected.

Left-click uses Invoke and right-click uses ShowContextMenu. The user may see the overflow briefly. When there is no native identifier, only the menu path accepts a unique exact tooltip match. If activation fails, RustBar can focus an existing task after rechecking the executable. RustBar never selects a context menu command.

The [Windows notification icon sample](https://learn.microsoft.com/en-us/windows/desktop/shell/samples-notificationicon) documents the single-application restriction for GUID registrations. Location checks do not transfer registration ownership. The original process continues to receive click events and to send updates through Windows.

In **Direct** and **Local**, a registered client can be moved to RustBar overflow without losing its callback. The arrow changes a per-registration display flag. An application setting its own NIS_HIDDEN state still hides the registration entirely. Cached shortcuts in Local have no live menu. Existing Windows registrations remain owned by the original shell.

## Cooperative handoff

The [client module](client/registration.rs) runs in the application that owns the callback window. Pass the existing NOTIFYICONDATAW and negotiated callback version to Registration::adopt. The module checks the window process and validates the current registration with NIM_MODIFY. It accepts a message, icon and tooltip, optional GUID and show-tip flags, and callback versions 0, 3 or 4. Keep the owner window and icon handle alive. Stop independent writes to that icon while this registration object manages it.

Call follow on the owning thread to detect the private host. It registers the icon in RustBar and negotiates the callback version before requesting removal of the application's Windows copy. If the destination rejects registration, the Windows icon remains. If the source cannot be removed, the module attempts to undo the new registration. A brief overlap is possible because the two hosts have no shared transaction. Updates go to the active host. Keep polling to recover after RustBar exits. If Windows cannot restore a registration immediately, retry later. The client does not install a background service.

Call restore before returning to Windows and keep the object alive until the icon is no longer needed. Dropping the object removes its registrations. Applications that already use a standard tray hosted by RustBar need no transfer. Nonparticipating applications are still mirrored through the Windows interface. The [Shell_NotifyIconW API](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw) has no bulk ownership transfer operation.

To verify recovery, run the packaged examples\handoff.exe --expect-fallback with Explorer running. Start RustBar during the first few seconds, then quit RustBar before the 14-second test ends. The example requires a Windows-to-RustBar transition and a return to Windows. It verifies a final Windows update and removes its own icon.

## Direct registration

The [example client](examples/direct_client.rs) is a working Rust implementation for Windows x64. With RustBar in any mode on an Explorer desktop, it registers a small icon, updates its tooltip for twelve seconds and removes it. Click the icon to print an activation event. Right-click requests a context menu. The example has no persistent settings.

The direct window class is `RustBar_TrayHost`. Use a synchronous WM_COPYDATA request with a timeout. Set dwData to 1. The little-endian payload uses the following wire layout. Numeric offsets are in bytes from the beginning of the request.

| Offset | Meaning |
| --- | --- |
| 0 | Marker 0x34753423 |
| 4 | NIM_ADD, NIM_MODIFY, NIM_DELETE, NIM_SETFOCUS or NIM_SETVERSION |
| 8 | Wire structure length, 956 for the example |
| 12 | Owner window handle, 32-bit wire representation |
| 16 | Icon identifier |
| 20 | NIF flags |
| 24 | Callback message in the WM_USER to 0xffff range |
| 28 | Icon handle, 32-bit wire representation |
| 32 | UTF-16 tooltip, at most 127 characters followed by a zero |
| 288, 292 | State and mask |
| 296 | Balloon body, 256 UTF-16 code units |
| 808 | Notification version |
| 812 | Balloon caption, 64 UTF-16 code units |
| 944 | Optional GUID |

A successful request returns 1. Keep the owner window alive and process callback messages. RustBar snapshots the icon during registration or modification, so the sender retains ownership of its HICON. Tray records are keyed by GUID or window and icon ID. A version 4 callback packs pointer coordinates in wParam and the event with icon ID in lParam. Earlier versions receive the legacy callback form. The registry is bounded at 512 entries. Basic balloon messages are surfaced in Activity. NIM_SETFOCUS acknowledges an existing record without moving keyboard focus.

## Reproducible checks

```powershell
cargo test --release --locked explorer_menu_fixture -- --ignored --nocapture
cargo test --release --locked verify_remaining -- --ignored --nocapture
cargo test --release --locked closed_inventory -- --ignored --nocapture
cargo test --release --locked native_shell_cycle -- --ignored --nocapture
cargo build --release --locked --example direct_client
```

The Explorer fixture registers a disposable icon before starting the private host. It checks that Windows still owns the registration and verifies left-click and right-click delivery without using the tooltip for matching. This test may open the Windows overflow surface. It never selects an item in a context menu.

The desktop test creates a private desktop and never switches the visible input desktop. A test window simulates the previous shell tray disappearing and another one returning. The test verifies that the private endpoint and direct registration survive. A standard Shell_NotifyIconW client registers, modifies and removes an icon. The test verifies both buttons, state transitions and balloon text. A child process then registers through the Windows API before a simulated host replacement. The test posts TaskbarCreated to that client only and verifies a fresh registration, rejection of the old identity and delivery of a click. The client exits without deleting its new registration. The host must discard the orphaned icon. The child test is launched by the parent fixture only.

The host uses undocumented Windows transport details. Test each target Windows build before deployment. This is a notification-area provider, not a complete replacement for other Windows shell components. No registry change or Explorer termination is required for the tests.

## Standalone compatibility

The isolated `native_shell_cycle` test uses a real Windows client on a disposable desktop with RustBar as the only tray receiver. Results are specific to this shell. Explorer behavior on the input desktop can differ.

| Request | Observed behavior |
| --- | --- |
| Shell_NotifyIconGetRect | Unsupported. The registered fixture returned E_FAIL. |
| ABM_NEW | Registration refused. No work area was reserved. |
| ABM_GETTASKBARPOS | No taskbar rectangle returned. |
| ABM_QUERYPOS | Not attempted after ABM_NEW failed. No position negotiation is implemented. |
| NIF_INFO | The latest pending text for each registration reaches Activity. An empty update cancels it. Removing an icon drops its pending notice. |
| NIN_BALLOONSHOW | No native balloon appears. No show event is sent. |
| NIN_BALLOONHIDE | Clearing queued text does not send a hide event. |
| NIN_BALLOONTIMEOUT | Activity has no native balloon timeout. |
| NIN_BALLOONUSERCLICK | Activity entries do not forward balloon clicks. |

The test checks the callback queue after updates and cancellation. It does not simulate a user clicking a native balloon. Ordinary left and right clicks on the icon retain their versioned callback behavior.
