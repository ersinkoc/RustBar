# RustBar plugins

A data plugin is a small JSON document supplied by a local producer. RustBar renders the current snapshot and can dispatch a built-in action. RustBar never starts the producer itself. A producer can be a build step, a scheduled script or an application that exports local state.

## SDK

The [Rust SDK](sdk/README.md) includes a project generator, an allocation-free encoder, native tests, build tooling and a compiled example. Run `rustbar.exe --check-widget <file>` to test a widget locally without installing it. A WebAssembly widget is executed with synthetic data during validation.

## Themes

![Theme preview and verified publisher in the RustBar theme store](docs/screenshots/themes.png)

Open **Plugins → Themes** or launch with `--themes`. Select a card for a preview, star favorites, then choose **Apply theme**. The theme sets the scene, three palette colors, material and density. **Undo** restores the previous appearance, including a custom wallpaper path. The current theme, favorites and one previous appearance are stored locally. The motion preference is preserved.

The eight bundled presets work offline. **Refresh themes** fetches the signed official `examples/themes.json` catalog for this session and validates its publisher, type, increasing revision floor, identifiers, colors and bounds. Theme definitions reference bundled landscapes and cannot load code or arbitrary URLs. A custom widget repository does not replace the official theme source.

## Version history

![Version history and update controls](docs/screenshots/versions.png)

Choose **Plugins → Versions** or launch with `--versions`. Successful verified store updates preserve up to five earlier builds of each managed widget. RustBar records local backup times and identifies builds by SHA-256. **Roll back** requires a second click. Restore verifies both the selected backup and the current installation before replacing the file. Modified installations stay untouched. The replaced build is available for a return to the newer version.

Rollback pauses automatic updates for that widget without reducing the catalog revision floor. Choose **Resume updates** and enable global **Auto-update** to follow signed releases again. Restored WebAssembly builds require fresh approval. Select **Review permissions** on the Versions page to review the restored build before granting access. Manual imports, SDK builds and installations from unsigned repositories have no automatic version history. Missing backups cannot be reconstructed. Backups are stored under the local plugin directory in `.versions`.

## Online store

Open **Plugins → Store → Connect** to list the public catalog. **Review** downloads a selected file into memory. Check the source, filename, permissions and SHA-256 digest before installing. Cancel discards the pending download. The digest identifies the reviewed bytes. The official catalog requires a valid publisher signature and a matching digest for every download. A fresh install never overwrites an existing file. Click **Installed** to manage a local copy. To remove a widget, disable it first, remove it from boards and delete its file using **Open plugins folder**.

The [Daily collection](docs/DAILY-COLLECTION.md) adds eight signed native shortcuts and three SDK examples with offline previews.

The default source is the public GitHub repository `ersinkoc/RustBar`. To use another publisher, set `RUSTBAR_STORE` to `owner/repository` before starting RustBar. Use letters, digits, hyphens and underscores in each part. Publish regular lowercase `.json` or `.wasm` files in `examples/plugins` on the main branch. Custom catalogs are marked unsigned and support manual installation only. The client lists up to 64 matching files from these catalogs via api.github.com and fetches selected files from raw.githubusercontent.com. Requests use Windows curl with a nine-second timeout, no redirects and a 128 KiB response limit including the catalog. Public GitHub rate limits apply. The store operates independently of connected services.

## Signed updates

Choose **Plugins → Store → Auto-update** to opt in. RustBar checks the official catalog when enabled, when you refresh, and at startup and every six hours while it has managed installations. The initial setting is off. Only files installed through the verified store receive update receipts. Bundled, manually copied and third-party files stay independent. The client skips missing files, modified copies and links. It writes each verified replacement to a temporary file in the same directory and renames it after checking the installed bytes again.

Data widgets refresh on the next scan. A changed WebAssembly file is installed with execution disabled. Choose **Installed → Enable** to review and authorize the new bytes. The local settings file contains installation digests, the highest accepted catalog revision and the update preference. A catalog older than that revision is rejected.

### Recovery and uninstall

![Review of affected boards, permissions and backups before uninstalling a widget](docs/screenshots/remove.png)

Before an update or rollback, RustBar saves the current bytes and a pending record under `.versions/<filename>/`. On restart RustBar compares the active file with the old and new digests. It finishes a matching replacement, revokes prior WebAssembly permission and keeps restored builds paused. A different local edit is left untouched. The record is cleared after the new receipt is saved or the original installation is confirmed.

In **Plugins → Installed**, select the trash icon on a widget to review the affected boards, Spotlight pin, WebAssembly approval and backup list. Cancel leaves the installation unchanged. **Keep backups** starts enabled. Turn it off to remove verified snapshots for this widget. Confirm with **Uninstall**. Kept snapshots become available under **Versions** after reinstalling the same managed widget from the signed catalog. Replacing the widget on disk while the review is open cancels removal.


### Publisher workflow

The official catalog is `examples/catalog.json`. Its envelope contains a UTF-8 payload string and a hexadecimal P1363 ECDSA P-256 signature over the exact payload bytes with SHA-256. The payload binds the repository, increasing revision and filenames to SHA-256 digests. The public key from `examples/publisher.hex` is compiled into the application. The network cannot replace this trust anchor. Verification authenticates the signing key, not the behavior of a widget.

After reviewing the files, run `./packaging/sign-catalog.ps1 -Revision N` with PowerShell 7 on the signing account. Set N to a higher catalog revision. Publish the catalog and widgets together. JSON is hashed as UTF-8 with LF line endings. The application version is independent. The signing key named `RustBar.PluginPublisher.P256` stays in the current user's Windows CNG key store with export disabled. The initialization switch is for a new publisher only. Losing that key requires distributing a new trust anchor in an application build.

## Executable widgets

The store offers **Free memory** (available RAM percentage), **Load meter** (mean CPU and memory utilization) and **Peak load** (the larger of CPU and memory utilization). Each example ships with matching WAT source.

Drop `examples/plugins/load-meter.wasm` onto **Plugins**, review the permissions and choose **Allow and run**. Select **Installed** to pin the computed CPU and memory average or add it to a board. The matching source is `examples/load-meter.wat`. The module is interpreted by wasmi. No native executable, WASI, filesystem, network or shell imports are exposed.

Approval is recorded in local settings for a specific widget ID and SHA-256 digest. Changed bytes require another review. **Disable** revokes approval. Copying a new file into the plugins directory alone grants no permission. Each approved widget runs in a fresh instance on the background catalog refresh, typically every two seconds, even when the panel is closed.

- Provide a binary WebAssembly module of at most 128 KiB without imports. Export linear memory as `memory` and a function `render(i64, i32, i32) -> i32`.
- Inputs are Unix time in seconds, CPU percentage (−1 when unavailable) and memory percentage.
- Write a UTF-8 format 1 snapshot at memory offset zero or export `rustbar_output() -> i32` with its offset and return its byte length from 1 through 16,384. Omit actions and sources. The host checks the same field bounds as for JSON data.
- The runtime allows 2 MiB of linear memory, one table with up to 1,024 entries and 200,000 fuel units per invocation including initialization. Traps or invalid output produce an error card.

## Browse and install

Open **Plugins** (`--plugins`). Search the offline catalog, review installed widgets or inspect connected services. Install a bundled widget and add it to the selected board. Use **Pin** for the dock. Disabling a widget preserves its file and board placements. Re-enable it to resume displaying its data.

To import a local widget, drop one regular UTF-8 JSON file onto **Plugins**. Use a lowercase `.json` extension and a filename stem of 1–80 ASCII letters, digits, underscores or hyphens. Imports are limited to 16 KiB and never overwrite an existing file. RustBar copies the document. For continuous external updates, publish directly into the plugins directory.

## Built-in data sources

The six files under `examples/plugins` use manifest format 2. They reuse RustBar's local readings. Choose one `source` from `cpu`, `memory`, `downloads`, `power`, `agents` and `windows`. Availability depends on hardware and enabled monitors. The following example uses the same fields as format 1 with a required source and a fallback value. RustBar supplies the live value and chart data where available. Format 1 remains supported for producer snapshots and omits the source field.

```json
{
  "version": 2,
  "title": "Memory load",
  "source": "memory",
  "value": "—",
  "action": "overview"
}
```

Local manifests cannot run code or request a URL. HTTPS services use separate configuration and require explicit opt-in.

## First plugin

1. Open **Boards** and select the three dots on a card, then **Open plugins folder**.
2. Save the example below as `build.json` in that folder.
3. Choose **Build pipeline** in the widget list. To also show the latest value on the dock, select **Pin** beside the entry.
4. Edit the file. The card refreshes in approximately two seconds. To stop using a plugin, unpin it, replace its card and remove its file.

```json
{
  "version": 1,
  "title": "Build pipeline",
  "value": "8 / 12",
  "detail": "Running tests",
  "progress": 66,
  "action": "activity"
}
```

## Live system drive example

From a PowerShell session in the extracted folder, run the included example once or keep it open with `-Watch`. The latter updates every ten seconds until Ctrl+C. It reads drive capacity and publishes `system-drive.json` under the current user's RustBar plugin directory. It does not configure a startup task.

```powershell
.\examples\system-drive.ps1 -Watch
```

## Protocol v1

The folder is `%LOCALAPPDATA%\RustBar\plugins`. Use a stable filename ending in lowercase `.json`. Its stem is the identifier. For consistent reads, write to a temporary file in the same folder and replace the destination atomically. Use UTF-8. Keep the directory below 128 entries. Only regular files up to 16 KiB are parsed.

| Field | Type | Constraints |
| --- | --- | --- |
| version | integer | Required, 1 |
| title | string | Required, nonblank, up to 96 UTF-8 bytes |
| value | string | Required, up to 128 bytes |
| detail | string | Optional, up to 320 bytes |
| progress | integer | Optional, 0 to 100 |
| series | array of integers | Optional, up to 60 samples from 0 to 100. A nonempty series takes precedence over progress. |
| action | string | Optional, one of overview, launcher, activity or focus. Focus toggles the timer. |

Unknown fields, unsupported versions and out-of-range values are rejected. The picker shows a count of invalid documents. Text is displayed as supplied. Keep secrets and private information out of files that can appear on the desktop.

## Optional connected services

Open **Studio → Open services folder**. Copy either file from `examples/services` to `%LOCALAPPDATA%\RustBar\services`. Inspect the URL, then choose **Enable HTTPS**. Open a card picker in Boards and select the connected service. **Refresh** fetches updates manually. Automatic refresh runs about every five minutes. Disable HTTPS to stop future requests.

```json
{
  "title": "GitHub Status",
  "url": "https://www.githubstatus.com/api/v2/status.json",
  "value": "/status/indicator",
  "detail": "/status/description"
}
```

Each file supplies a title, an HTTPS endpoint and a JSON Pointer for the value. Optional detail and progress fields are also JSON Pointers. Strings, numbers and booleans are supported. Progress is an unsigned percentage. The reader processes up to eight entries with 8 KiB configurations, a six-second timeout and a 1 MiB response limit. Requests use the Windows system curl executable without a user curl configuration. Redirects and custom authorization headers are unsupported. Use public endpoints without secrets in the URL. The examples request GitHub service status and the latest public Rust release. Nothing is installed automatically.

## Catalog trust

Widget and theme catalogs are verified against a policy shipped in RustBar. Each entry binds a repository identity to a P-256 public key and an inclusive revision range. The expected repository comes from application policy. A signed payload must declare that exact publisher. The public key fingerprint hashes its 65 uncompressed SEC1 bytes. Keys in downloaded data cannot grant trust.

For rotation, distribute a build with the retiring key ending at revision N and the replacement starting at N + 1 before publishing the replacement catalog. Keep the existing per-catalog revision floor. Revoking a key in a new build disables it across all ranges. A key shared by different publisher names is rejected. Policy changes take effect after application update. An offline older build cannot learn a subsequent revocation. An existing installation does not automatically remove previously approved widgets.

The only active catalog publisher is `ersinkoc/RustBar`. Independent identities and rotation are tested with synthetic signed fixtures. Third-party sources remain manual and cannot update official receipts. Community updates require a separate enrollment and namespace design. RustBar executable updates continue to use a separate signing key.
