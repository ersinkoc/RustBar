# RustBar native tray

## Choosing a provider

RustBar can own the notification area on a desktop without an existing Windows tray. It creates a hidden native message window on the same thread as the dashboard and maintains its own registration table. The dashboard renders copied icons directly from that table. Windows Explorer is not needed for this path.

With Explorer running, RustBar starts a private endpoint and automatically discovers controls from the primary notification area and any open overflow window. **Automatic tray** combines both sources and preserves their event routes. RustBar refreshes the list while the dashboard is closed. Explorer continues to own standard registrations. Controls in a closed overflow window may be unavailable.

Choose **Independent tray** or launch with `rustbar.exe --standalone --tray` to show direct clients only. Choose **Automatic tray** or use `--bridge --tray` to include Explorer again. Direct clients stay registered across switches. RustBar discards results from any scan started before a switch.

RustBar deduplicates Explorer controls by runtime identity. A unique nonempty tooltip shared by one direct registration and one Explorer control favors the direct registration. Ambiguous names retain separate controls. Pins use the first line of the tooltip and can therefore affect multiple controls with the same label.

## Direct registration

The [example client](examples/direct_client.rs) is a working Rust implementation for Windows x64. With RustBar in either mode on an Explorer desktop, it registers a small icon, updates its tooltip for twelve seconds and removes it. Click the icon to print an activation event. Right-click requests a context menu. The example has no persistent settings.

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
cargo test --release --locked native_shell_cycle -- --ignored --nocapture
cargo build --release --locked --example direct_client
```

The desktop test creates a private desktop and never switches the visible input desktop. A standard Shell_NotifyIconW client registers, modifies and removes an icon. The test verifies both buttons, state transitions and balloon text. A child process then connects to the same desktop, receives a click and exits without deleting its registration. The host must discard the orphaned icon. The child test is launched by the parent fixture only.

The host uses undocumented Windows transport details. Test each target Windows build before deployment. This is a notification-area provider, not a complete replacement for other Windows shell components. No registry change or Explorer termination is required for the tests.
