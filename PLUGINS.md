# RustBar data plugins

A plugin is a small JSON document supplied by a local producer. RustBar renders the current snapshot and can dispatch a built-in action. RustBar never starts the producer itself. A producer can be a build step, a scheduled script or an application that exports local state.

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
