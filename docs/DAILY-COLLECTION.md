# Daily collection

RustBar 0.3.40 ships with [catalog revision 2](../examples/catalog.json).
Go to **Plugins → Store**. Search by title, filename or the words on a card.
The offline view includes the eleven new entries. **Refresh** contacts GitHub
for the signed full catalog. Scheduled requests also run if automatic updates
are enabled. GitHub sees your network address and requested file paths.

![Daily collection](screenshots/collection.png)

## Built-in destinations

Choose **Details** to inspect the publisher, file digest, data use and image
before opening the selected board or panel. Existing matching layouts are
reused. Adding a board is subject to the twelve-board limit. Opening a
destination never grants a WebAssembly module permission to run.

| Destination | Contents | Data use |
| --- | --- | --- |
| [Markets](../examples/plugins/daily-markets.json) | FX · Crypto · Sessions | Refresh sends selected pairs to Frankfurter or Coinbase. Quotes stay in memory. Exchange hours use the local clock. |
| [Daily Planner](../examples/plugins/daily-planner.json) | Habits · Priorities · Bills | Habits, task titles, work hours and renewal amounts are saved in local settings only. |
| [World Time](../examples/plugins/daily-world.json) | Clocks · Shared hours · Year | Time zones are stored locally. Clocks and overlap calculations work offline. |
| [System Pulse](../examples/plugins/daily-pulse.json) | CPU · Memory · Network | Uses local CPU and process memory. Network tests contact Google or ipify only on request and expose your public IP. |
| [Utilities](../examples/plugins/daily-utilities.json) | Units · Words · Keep Awake | Text stays in this session. Paste reads the clipboard on request. Keep Awake makes a temporary power request. |
| [Reminders](../examples/plugins/daily-reminders.json) | Water · Breaks · Quiet hours | Schedules are local. Timers start disabled and pause during focus sessions and quiet hours. |
| [Screen Time](../examples/plugins/daily-screen-time.json) | Day · Week · Privacy | Usage recording requires opt-in. App totals stay on this device. Opening this panel does not enable tracking. |
| [Shelf](../examples/plugins/daily-shelf.json) | Files · Clipboard · Privacy | Uses local file references and Windows privacy status. Opening Shelf does not start the camera or microphone. |

The eight JSON files are portable version 1 information cards. Older clients
can display the descriptions. Starting in 0.3.40, only a matching signed
official file can open its assigned local destination. The file cannot supply
a command or URL. Preview images are bundled with the executable and selected
by the signed file digest. A newer accepted revision prevents a downgrade to
the older bundled catalog.

![Verified Markets review](screenshots/collection-details.png)

## Runnable SDK examples

The sandbox supplies Unix time and CPU and memory percentages. Each module
uses the subset described below and has no imports. **Review permissions**
and **Allow and run** are required for installation. Review the
[SDK walkthrough](../sdk/README.md#daily-collection-recipes) to build your own.

| Source | Published module | Data use |
| --- | --- | --- |
| [Day arc](../sdk/recipes/day_arc.rs) | [day_arc.wasm](../examples/plugins/day_arc.wasm) | Shows UTC time and elapsed day percentage using the host clock. No network or files. |
| [Week path](../sdk/recipes/week_path.rs) | [week_path.wasm](../examples/plugins/week_path.wasm) | Monday-based UTC week progress using only the host clock. No network or files. |
| [Load gap](../sdk/recipes/load_gap.rs) | [load_gap.wasm](../examples/plugins/load_gap.wasm) | Compares CPU and memory percentages from the host. No process names, network or files. |

![Three SDK examples rendered in RustBar](screenshots/catalog-sdk.png)

## Verification

Run the following from the matching release checkout. The final command
downloads the current catalog and all twenty files. It expects revision 2
and fails if the live catalog has advanced.

```powershell
cargo test --locked --release collection::signed_offline_cards
cargo test --locked --release store_details::tests
cargo test --locked --release store::tests::published_daily_collection -- --ignored --exact
```
