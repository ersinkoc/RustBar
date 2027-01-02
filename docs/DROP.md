# RustBar Drop

## Start with the PC

1. Open **Drop**. Click the network address to cycle through local private IPv4 interfaces. Choose the address reachable from the phone. VPN and virtual interfaces may also appear.
2. Select a dedicated local NTFS receive folder if needed. The default is **Send only**. Never select a startup, application, shared or system folder.
3. Choose **Start session**. The listener binds to the selected address on a temporary port. The QR expires after two minutes. Keep it private. Do not post screenshots of a live invitation.
4. Scan with a browser on the same trusted network. Match the displayed IP and port. RustBar creates a new self-signed TLS certificate for each session. The phone must authenticate that certificate before sending a pairing request. Compare all 64 hexadecimal digits of its SHA-256 fingerprint with the PC, in order. If the certificate differs, cannot be inspected or cannot be trusted for this connection, disconnect. Do not disable browser protection or install a device-wide trust root. Some mobile browsers cannot complete this flow.
5. On the phone select **Request pairing**. Compare both six-digit codes and check the requesting address. Only approve the expected phone. The platform name is reported by the browser and is only a hint. Decline ends the invitation. Do not approve a mismatched code.
6. **Disconnect** ends sharing. Sessions also stop after 15 minutes from approval, on Windows lock or on exit. Closing the browser alone is not a disconnect. There is no background listener before Start.

If the phone cannot reach the PC, check that both devices are on the same private network and can communicate. RustBar does not change firewall rules or configure routing. Public networks, client isolation and existing firewall policies may prevent access. No internet service is required for the transfer.

## Transfer behavior

- The PC shares only files selected through the picker, an external file drop or the Shelf drag target. Directories and symbolic links are rejected. The phone chooses individual downloads. A completed send indicates that the PC finished writing the response. The phone still controls saving.
- Use the phone file picker for multi-file upload. The browser sends the queue in order. Failed uploads can be retried independently. Cancellation cannot recall bytes already delivered. Retry consumes another item slot. A file can be up to 256 MiB. A session accepts 32 items in total and reserves up to 1 GiB for declared uploads, including cancelled attempts. Large downloads require browser memory.
- Incoming data is written to a temporary file in the chosen folder. On Windows the receiver writes the Internet Zone.Identifier stream before committing. A filesystem unable to store that stream cannot receive files. Unsafe names are rejected and unrecognized extensions gain a .download suffix. Collisions receive a numeric prefix. Completed files appear in Shelf, which stores local paths in settings. Inspect files before opening them. Drop never launches them.
- Use **Send clipboard text** on the PC or **Send text** on the phone for up to 8 KiB of UTF-8. **Copy from phone** and **Copy from PC** copy only on request. Links are displayed as text. Clear shared text or disconnect to stop making the current text available.
- The Dock chip reopens Drop. The Downloads page in Activity Island shows Drop progress when no normal download is active. The Drop panel always has the full queue.

## Protocol and limits

TLS 1.3 uses rustls and a session certificate created with rcgen. The QR contains a random invitation in a [URL fragment](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Fragment). The browser removes the fragment from the address bar, then submits the invitation only when pairing is requested. The initial request consumes it. A separate random credential authorizes the approved session. No cookies, external scripts, analytics or cloud relay are used. The six digits confirm the pairing request. They do not replace certificate verification.

The release test suite decodes the QR and tests TLS transfers on loopback with a temporary trust store. The opt-in mobile test launches Edge with Pixel 7 and iPhone 13 layouts and routes requests through a loopback-only TLS client that trusts the test certificate. It never changes the operating system trust store. These checks do not test physical camera scanning, mobile certificate prompts, Android Chrome, iOS Safari or actual Wi-Fi.

```powershell
cargo test --locked --release drop_link::
npm install --prefix target/drop-browser342 --no-audit --no-fund --ignore-scripts playwright-core@1.66.1
$env:NODE_PATH=(Resolve-Path target/drop-browser342/node_modules).Path
cargo test --locked --release drop_link::server::tests::mobile_layout_round_trip -- --ignored --exact --nocapture
```
