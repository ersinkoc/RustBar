# RustBar roadmap

This checklist tracks the Windows 11 desktop experience in the shared working tree. The baseline is **0.3.44**. See [release automation](docs/RELEASING.md) and the [English screenshots](README.md). Publication of a catalog does not establish that the matching application build has shipped.

## Progress

<!-- progress:start -->
**180 completed · 25 open · 205 tracked**

| Area | Done | Next | Verify | Blocked | Later | Research | Open |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Dock and motion](#dock-and-motion) | 40 | 1 | 0 | 0 | 0 | 0 | 1 |
| [Windows and virtual desktops](#windows-and-virtual-desktops) | 15 | 0 | 1 | 1 | 0 | 0 | 2 |
| [System tray](#system-tray) | 9 | 0 | 2 | 0 | 0 | 1 | 3 |
| [Activity Island and devices](#activity-island-and-devices) | 11 | 0 | 1 | 2 | 0 | 0 | 3 |
| [Meetings](#meetings) | 6 | 0 | 0 | 3 | 0 | 0 | 3 |
| [Notification center](#notification-center) | 8 | 0 | 0 | 2 | 0 | 0 | 2 |
| [Boards and daily tools](#boards-and-daily-tools) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Extensions and themes](#extensions-and-themes) | 14 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Developer tools and agents](#developer-tools-and-agents) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Reliability and distribution](#reliability-and-distribution) | 11 | 0 | 0 | 1 | 1 | 0 | 2 |
| [Launcher and quick access](#launcher-and-quick-access) | 3 | 0 | 1 | 0 | 0 | 0 | 1 |
| [AI and developer widgets](#ai-and-developer-widgets) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Bar customization](#bar-customization) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Desktop shortcuts and devices](#desktop-shortcuts-and-devices) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Daily widget catalog](#daily-widget-catalog) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| [Interactive website](#interactive-website) | 0 | 0 | 0 | 0 | 4 | 0 | 4 |
| [Smart performance mode](#smart-performance-mode) | 4 | 0 | 2 | 0 | 0 | 0 | 2 |
| [RustBar Drop](#rustbar-drop) | 9 | 0 | 1 | 0 | 0 | 0 | 1 |
| [Liquid Glass materials](#liquid-glass-materials) | 7 | 0 | 0 | 0 | 1 | 0 | 1 |
| **Total** | 180 | 1 | 8 | 9 | 6 | 1 | 25 |
<!-- progress:end -->

The table counts individual outcomes. A hardware check and a new installer each count once, so the totals measure scope rather than hours or release readiness. The proposed order below carries no deadline or version commitment.

## What to do next

Verify [RustBar Drop](#rustbar-drop) on physical Android and iOS browsers.

Verify game, video and mixed-DPI coverage for [Smart performance](#smart-performance-mode).

Verify LCH-02 in isolated browser profiles. Continue the existing verification queue independently.

1. **Trace the remaining Windows stalls.** Repeat the clock and scheduler tests on a different Windows host. Capture a severe interval with the concurrent [wake measurements](docs/WAKE.md) and compare the standard queue against the optional event path under controlled background load.
2. **Verify shell compatibility.** Repeat WIN-11 on a second Windows build and at the minimum supported version.
3. **Verify monitor behavior.** Use WIN-09 to confirm the tested display mapping with real disconnects and changing primary displays.
4. **Resume live notification checks.** Use NTF-08 and NTF-09 only with the approved self-chat markers and a unique verified target. Keep live calls, personal messages and physical devices out of unattended tests.

## How to maintain this file

- A checked box means the stated outcome has evidence. Separate implementation, live detection, command execution and publication when they can succeed independently.
- **@Next** is proposed near-term engineering work. **@Verify** has an implementation and needs the named check. **@Blocked** needs an external prerequisite. **@Later** is proposed future scope. **@Research** has an unresolved feasibility question.
- Keep each ID stable. When closing an item, change its box to `[x]` and add the test name, commit or a short result. The update script removes the old queue label. If it regresses, reopen the same ID. Leave unrelated tasks unchanged.
- For a new task, use the next unused ID in its area. Give it one observable completion condition. Record the prerequisite on blocked checks. Keep sensitive content out of test notes.
- From the repository root, run `.\scripts\roadmap.ps1 -Update` after edits, then `.\scripts\roadmap.ps1 -Check`. Running the script without flags prints the live counts without writing. Review the roadmap diff with the implementation.

## Work by area

### Dock and motion

- [x] **VIS-01** Render a floating dock with separate hit regions and click-through gaps. Covered by `desktop::island_region`.
- [x] **VIS-02** Magnify the hovered icon and its neighbors with damped springs and fixed hit targets. Spring tests compare 60 Hz and 120 Hz integration.
- [x] **VIS-03** Drive pointer lighting, scene parallax and panel transitions from motion settings. `light_settles_and_reduced_motion_resets` checks the rest state.
- [x] **VIS-04** Offer Mica, Acrylic and solid surfaces, accent colors, spacing controls, six landscapes and local wallpaper import. See [Personalization](README.md#personalization).
- [x] **VIS-05** Derive media colors from cover art and show output peaks in Vinyl, Halo and Island views. Covered by palette and meter tests.
- [x] **VIS-06** Establish a repeatable CPU, memory, GPU and frame-time baseline. Record the machine, refresh rate, build, warm-up and five-minute idle samples with the dock visible and hidden. Evaluate the proposed idle CPU target below 0.5%. [Five-minute samples](docs/PERFORMANCE.md#idle) passed at 0.064% visible on an isolated desktop and 0.066% hidden on the interactive desktop. Replayed both from the archived counters.
- [x] **VIS-07** Capture a 120 Hz trace for dock magnification, Island expansion and page changes. Report median and p95 frame time and missed frames against an 8.33 ms frame budget. The [120 Hz scheduling trace](docs/PERFORMANCE.md#120-hz-scheduling-trace) recorded 1, 14 and 3 deadline misses respectively. Display refresh was 60 Hz. Native 120 Hz presentation is unverified.
- [x] **VIS-08** Check contrast, focus indicators, reduced motion and effects with Windows transparency disabled. The English preview run covered a custom wallpaper with Motion off, opaque material and the [launcher selection](docs/screenshots/commands.png). Windows transparency was off. The four primary and secondary text pairs on the base and card backgrounds measured 7.22–17.35 to 1. Visual checks are English-only. Catalog parity is tracked in REL-01.
- [x] **VIS-10** Reuse the native Island surface during expansion, batch decorative paths and verify the click-through area at five DPI scales. See the [before/after trace](docs/ISLAND.md) and `desktop::island_region`.
- [x] **VIS-11** Preserve transparent gaps in Island screenshots and recordings. The [English animation](docs/screenshots/island-motion.webp) passed pixel checks on 192 frames. The native region and PNG probes cover the exterior and dock gaps.
- [x] **VIS-12** Separate worker wake delay, foreground dispatch and draw time. Move display enumeration to the background, reuse tray counts and share Island textures. The [60 Hz control](docs/TIMING.md) completed 1,440 scheduled draws with no misses.
- [ ] **VIS-13** @Next Verify every frame at 120 Hz. [Audited all nine late intervals and nine unseen IDs](docs/GLASS-TIMING.md). The paired 4K run measured 27 late intervals and 19 unseen markers on 0.3.44 versus 25 and 10 on 0.3.43. Investigate the 49.77 ms interval at ID 436 and repeat under matched load.
- [x] **VIS-40** Retain a compositor tick arriving before the UI waits. Test stale wakes, queued fallback and 2,048 concurrent ownership races. Compare both clock paths and preserve the original threshold.
- [x] **VIS-41** Replayed all 35 late intervals and all 11 unobserved IDs from the 0.3.21 shipping comparison. Recorded return, wake, post, dequeue, paint and adjacent desktop timing.
- [x] **VIS-38** Correlated a 120 Hz native pass with Windows thread scheduling, measured post completion and replaced the benchmark's shared trace lock. Replayed all 40 missing IDs from the final 0.3.20 comparisons against paint and adjacent desktop samples.
- [x] **VIS-39** Added an opt-in single-window event wake with a queued fallback after one unclaimed tick. Tested signal ownership, reversed run order and shipping defaults. Kept the standard message loop as default.
- [x] **VIS-36** Traced both sides of the nine archived callback delays and compared the three missing 0.3.19 markers to adjacent paints and output timestamps. Tested restricted CPU placement and discarded it after regressions.
- [x] **VIS-37** Cached case-preserving launch paths and normalized identifiers for dock pins. Streamed running groups and checked reordering, case changes, removal and unchanged pin sets.
- [x] **VIS-20** Reconstructed all 14 native gaps and 12 unconfirmed markers from 0.3.11. Added clock wake, dispatch, draw and return probes, a single pending frame request per visible window and a 2 ms foreground batch budget. Removed console writes from marker painting and checked IDs 20 and 600 again. See the [stage and marker tables](docs/PIPELINE.md).
- [x] **VIS-21** Matched the two long intervals and five missing IDs from the 0.3.12 readback with dispatch and paint events. Removed forced Island repaint during clipping and recorded [paired measurements](docs/DELIVERY.md).
- [x] **VIS-22** Clip the taskbar and dashboard separately. Check transparent dashboard wings, dock corners and Island hit regions across five scale factors and on packaged windows.
- [x] **VIS-23** Measured the [seven late intervals and eight unseen IDs](docs/DISPATCH.md) from 0.3.13 against the clock, dispatch, adjacent paints and output samples. Added a comparison using the archived binary on the same display.
- [x] **VIS-24** Verified two changing backing swatches, both hit targets, four corners and eight invariant strip pixels on the live 3840 × 48 primary Windows taskbar. Full-width mode follows the system strip even with the direct tray provider. See the [attended probe](scripts/test-live-glass.ps1).
- [x] **VIS-25** Open and resize the floating Island without resizing the native window on supported displays. Recorded eight clip operations and zero resizes in both final passes. Verify the hidden area on both edges and five DPI scales.
- [x] **VIS-26** Traced both late callbacks and marker 509 from 0.3.14. Added queue instrumentation and compared three timing configurations with the original build and an independent Windows timer. Retained all observed delays.
- [x] **VIS-27** Added activity-specific taskbar indicators and progress arcs, richer Island ribbons and new English worktree and board review screens. Verified the dock and Island alpha masks.
- [x] **VIS-28** Traced callbacks 184, 540, 896 and 968 and output ID 298 from 0.3.15. Verified simultaneous counter gaps on alternate logical processors in 16 of 16 predicted windows with RustBar closed and zero of 16 controls. The exact trigger remains under investigation.
- [x] **VIS-29** Shared spring coefficients across dock icons and added CPU and memory cards with rolling averages, peaks and valid sample counts. Verified the English [System Island](docs/screenshots/island-system.png) and a delayed spring step against three shorter steps.
- [x] **VIS-30** Verified the kernel scheduling path in 21 complete periods across 32 logical processors. Matched 1,014 samples to quantum end and group-generation transition, with no raw call stacks published. Kept VIS-13 open.
- [x] **VIS-34** Compared empty jobs, configured jobs and probe membership in two orders over 96 clock periods. Added a deadline replay and a separate native clock pilot. See [measurements](docs/GROUPS.md).
- [x] **VIS-35** Removed full window list allocations from Island pagination and shared mirrored arc geometry across dock effects. Added peak markers, percentage point changes and utilization gauges to System.
- [x] **VIS-33** Smoothed consecutive late spring steps without altering callback timing. Added a 24-sample Island download speed trace with reset on truncation or stale data and verified the English Island silhouettes.
- [x] **VIS-32** Compared clock stalls before, during and after a supervised governor service stop. Traced the four missing 0.3.17 IDs against adjacent output timestamps and compared two orders of CPU preference tests. See [measurements](docs/GOVERNOR.md).
- [x] **VIS-31** Added late-frame recovery to dock spring motion, a gradient agent activity chart and new English preview screens. Preserved raw callback timings and verified taskbar opacity and Island masks.
- [x] **VIS-18** Matched all 33 archived marker IDs against adjacent output timestamps and paint intervals. Replaced the Windows signal wait with a bounded compositor clock wait and recorded [paired runs](docs/CLOCK.md) in both orders. Kept VIS-13 open for the remaining gaps.
- [x] **VIS-19** Added the [Horizon player](docs/screenshots/horizon.png), persisted the selected layout and batched the Vinyl tick and reflection paths. Checked all three English views with `./scripts/preview.ps1 -Player`.
- [x] **VIS-17** Investigated all six long callbacks and 27 missing output IDs in 0.3.9. Added marker paint timing, a three-texture reader and CI replay. Five of the 27 IDs preceded an accumulated update. The earlier capture cannot resolve individual causes. See the [per-ID tables](docs/INTERVALS.md).
- [x] **VIS-16** Bind the main GPUI window to the intended display on creation. Check individual frame IDs on the Windows output using a test-only marker with a complement check. Observed 1,403 distinct IDs across all three phases. The [report](docs/OUTPUT.md) counts missing IDs separately from callback delays.
- [x] **VIS-15** Correlate callbacks with RustBar swap chain submissions using the performance counter. On the 4K 120 Hz secondary display, 1,436 calls succeeded and 704 distinct in-window presentation IDs were observed. One statistics sample was unavailable. The [replay](scripts/presentation-report.py) separates submission and presentation.
- [x] **VIS-14** Remove the inactive window cap and measure dock and Island callbacks on a [4K 120 Hz secondary display](docs/NATIVE.md). The callback rate rose from 29.75 to 119.25 per second. Vertical blank waits had a median interval of 8.333 ms. The display returned to 60 Hz.
- [x] **VIS-09** Added responsive Home controls. Verified Search, Studio and Close bounds, minimum target sizes, overlap and physical render size using GPUI scale overrides at [100%](docs/screenshots/layout-100.png), [150%](docs/screenshots/layout-150.png) and [200%](docs/screenshots/layout-200.png). The logical widths were 1040, 880 and 720 pixels. Run `./scripts/preview.ps1 -Dashboard`.

### Windows and virtual desktops

- [x] **WIN-01** Group running windows by executable, reorder groups per display and keep pinned launchers separate. Covered by `groups::tests`.
- [x] **WIN-02** Show six DWM previews, filter by group and support keyboard selection and window snapping. The native preview test registered six thumbnails and rebound them at 150% scaling.
- [x] **WIN-03** Provide top and bottom docking, automatic hiding and an optional primary taskbar mode with a restore path. See [Optional taskbar mode](README.md#optional-taskbar-mode).
- [x] **WIN-04** Render independent secondary task strips with paging and edge selection. The display fixture checked placement with sample tasks.
- [x] **WIN-05** Enumerate, create, rename and remove an inactive virtual desktop. The temporary desktop test preserved the original three desktops.
- [x] **WIN-06** Move a window by dragging its preview or using a keyboard shortcut. Pin and unpin a window across desktops. `desks::tests::move_fixture` exercised native operations on a disposable window.
- [x] **WIN-07** Switch desktops by name or keyboard, reject stale desktop IDs and offer native Task View when enumeration fails. See [Virtual desktops](README.md#virtual-desktops).
- [x] **WIN-08** Verified the packaged Overview UI with `cargo run --release --locked --example desktop_check -- --switch-test` on Windows build 26300. Pinned RustBar, moved a process-filtered preview to a new fourth desktop, switched there and confirmed the selected window gained foreground focus. Returned via Overview, checked placement and the restored popup style, removed the temporary desktop and verified the original three desktop IDs in order.
- [ ] **WIN-09** @Blocked Test a physical monitor disconnect, reconnect and primary-display change at mixed DPI. Verify that no strip is duplicated or left off-screen. Requires a supervised hardware change. See WIN-13 and WIN-14 for completed automated coverage.
- [x] **WIN-10** Keep monitor preferences attached to the same physical display after Windows changes display indices. Preserve older settings during migration. Covered by `legacy_display_slots_survive_reordering_and_disconnect`. Uses a hashed monitor interface ID with index fallback when unavailable.
- [ ] **WIN-11** @Verify Run the desktop lifecycle tests on the minimum supported Windows build and a second current build. Cross-build behavior remains unverified. See WIN-15 for the shell fallback.
- [x] **WIN-15** Rendered the [Task view fallback](docs/screenshots/fallback.png) with shell enumeration unavailable in the visual fixture. Confirmed window previews stayed visible and desk actions were replaced by Task view. Reproduce with `./scripts/preview.ps1 -Launcher`.
- [x] **WIN-13** Check the packaged dock and strip on two connected 3840 × 2160 monitors at 96 DPI. Both edges and both dock assignments passed three placement checks each on a private Win32 desktop. Run `python scripts/measure-isolated.py --mode displays` after packaging.
- [x] **WIN-14** Exercise detach, reconnect, primary reassignment, mirrored work areas and per-display preferences at 100%, 125%, 150%, 175% and 200% in `topology_changes_preserve_physical_roles_and_dpi_bounds`. These are simulated layouts.
- [x] **WIN-12** Separate packaged windows by application ID when a shared host has a unique packaged child. Group, pin and restore by identity, and route closed pins to Windows activation. Ambiguous windows stay separate by handle. Covered by `independent_packaged_apps_share_a_host` and `only_package_identities_are_accepted`.
- [x] **WIN-17** Verified startup on one 4K monitor with a saved secondary preference and all displays enabled. The packaged binary placed one dock at the top and bottom in separate runs. Use `python scripts/measure-isolated.py --mode missing-display`. Physical reconnection remains open under WIN-09.
- [x] **WIN-16** Verified Calculator and Clock icons, activation, saved pin identities, close and relaunch with real windows. Both passes used two ApplicationFrameHost windows. Each resolved to its own app group and retained the expected icon. Run the attended `packaged::tests::relaunch` probe with both apps initially closed.

### System tray

- [x] **TRY-01** Ship Automatic, Direct and Local providers in one executable. Keep private registrations across provider changes.
- [x] **TRY-02** Host standard registrations on a vacant desktop, handle re-registration and retire dead clients. See [Native tray](TRAY.md#one-host-automatic-discovery).
- [x] **TRY-03** Merge accessible Explorer controls, direct clients and historical overflow records while preserving their different capabilities.
- [x] **TRY-04** Match hidden icons against stable live controls, reject ambiguity and route original menus where supported. Covered by `surfaces::menu_tests`.
- [x] **TRY-05** Provide pinning, reordering, local hiding, overflow paging and an inspector that explains unmatched records.
- [x] **TRY-06** Verify cooperative handoff from Windows to RustBar and back with the packaged sample client. The client confirmed update and cleanup.
- [x] **TRY-07** Document the results of parallel desktop, secondary appbar and GUID continuity experiments in [TRAY.md](TRAY.md).
- [ ] **TRY-08** @Verify The six original overflow entries lack comparable per-record IDs. Their individual disposition remains unknown. See TRY-12 for the latest controlled comparison.
- [x] **TRY-12** On 0.3.15 both closed scans found 15 records, with no additions or absences across the open scan. All 10 visible controls mapped uniquely. Five entries were cache-only, four without a matching ID and one unresolved GUID. No ambiguous matches. The test compares keys in memory and prints counts without application labels.
- [ ] **TRY-09** @Verify Exercise an Explorer restart with mixed direct and Windows clients. Check for duplicate icons, stale menus and restored callback routes.
- [ ] **TRY-10** @Research Determine whether a supported mechanism can transfer existing registrations while Explorer is running without client cooperation. Require evidence of update, delete and callback continuity before claiming ownership. Explorer currently owns those registrations.
- [x] **TRY-11** Added isolated native registration tests for rectangle lookup, appbar registration and position, balloon coalescing, cancellation, deletion and absent callbacks. See [the compatibility matrix](TRAY.md#standalone-compatibility).

### Activity Island and devices

- [x] **ISL-01** Open compact and expanded Island layouts by click, keyboard or grip. Test pull direction and upper and lower hit regions.
- [x] **ISL-02** Combine media, focus, alerts, CPU, memory, transfers, power and agent sessions. Allow individual activity selection and wheel navigation.
- [x] **ISL-03** Show three-window preview pages, middle-click group inspection and optional delayed hover previews.
- [x] **ISL-04** Track BITS and growing partial downloads. Distinguish known percentages from unknown sizes. Covered by `downloads::tests`.
- [x] **ISL-05** Read battery, charging, saver and remaining-time states. Unit tests cover battery states and the Windows probe reported no battery on the test machine.
- [x] **ISL-06** Display microphone and camera usage indications from Windows capability timestamps without opening capture devices.
- [x] **ISL-07** Sample classic Bluetooth and BLE independently. Repeated native reads returned zero connections. Simulated connect, disconnect and unavailable-data transitions passed.
- [x] **ISL-08** Follow a Shell copy job hosted outside Explorer. The repeat test observed progress from 0% to 100% and verified all 4,096 files totaling 128 MiB.
- [ ] **ISL-09** @Blocked Observe a real accessory disconnect and reconnect using `signals::bluetooth_watch`. A spare device is needed. The last 120-second observation saw no physical transition.
- [ ] **ISL-10** @Blocked Verify charging, unplugging and low-power visuals on a battery-powered PC. Compare against Windows and check for duplicate alerts.
- [ ] **ISL-11** @Verify Compare privacy indicators with a user-controlled camera or microphone session. Record delay and missing indications without capturing media.
- [x] **ISL-14** Tested simultaneous and unavailable camera and microphone states, plus paired Bluetooth disconnect and reconnect samples and missing BLE reads. These automated fixtures do not access capture devices. ISL-09 and ISL-11 remain open for hardware checks.
- [x] **ISL-13** Added the on-demand [Frame timing panel](README.md#frame-timing). Verified the 12-second stop, display-rate detection, rate overrides and the English preview using archived callbacks.
- [x] **ISL-12** Added separate [file operation cards](docs/screenshots/island-files.png) with foreground selection and stable identities across reordering. Tested early removal and independent completion with two off-screen progress windows and simulated foreground changes. A real Windows Shell copy reached 100% and all 4,096 files (128 MiB) passed digest verification. Disappearance alone cannot distinguish cancellation from completion. Grouped windows without independent range controls expose only aggregate progress.

### Meetings

- [x] **CAL-01** Detect a supported toolbar only when one leave or end action and another supported control are present. Reject ambiguous actions and expire confirmation after five seconds.
- [x] **CAL-02** Verify Zoom in a live meeting. Four scans consistently identified mute, stop video, share and host end options.
- [x] **CAL-03** Verify Teams in a live meeting. Four scans consistently identified unmute, stop video, share and leave. The pre-join screen did not pass the call check.
- [x] **CAL-04** Verify Discord in a live voice channel. Four scans consistently identified the microphone toggle and disconnect. No video or sharing action was established by this check.
- [x] **CAL-05** Exercise seven commands on the isolated Windows test form and reject stale repeats. See `packaging/test-meeting.ps1`.
- [ ] **CAL-06** @Blocked Verify Discord camera and sharing controls in a private video-capable channel with both controls visible.
- [ ] **CAL-07** @Blocked Verify Webex detection in a private meeting. Record the client build, language and stable button roles.
- [ ] **CAL-08** @Blocked Validate actual command effects separately on Teams, Discord and Zoom in explicitly authorized private calls. Check the resulting state in each client, including cancellation of its sharing picker. Previous live tests were read-only.
- [x] **CAL-09** Exercise two concurrent client windows, switch the selected call, and close one between confirmation and dispatch. The stale target must receive no action. Passed with two local WinForms toolbars using `python scripts/measure-isolated.py --mode meetings`. The closed target was rejected and the surviving toolbar stayed unchanged. Live provider checks remain separate.

### Notification center

- [x] **NTF-01** Read Windows alerts on demand or during an opt-in live session. Discard stale asynchronous results after navigation.
- [x] **NTF-02** Provide source groups, search, priority stars, local read markers, snooze, mute, a one-hour quiet mode and an unread filter.
- [x] **NTF-03** Offer an opt-in in-memory timeline capped at 100 alerts. Test history clearing, deduplication and retention boundaries.
- [x] **NTF-04** Verify four real local Windows alerts, refuse a stale dismissal, remove only the selected alert and confirm three remained.
- [x] **NTF-05** Match a direct reply to a current Windows snapshot and a unique visible card. Reject replacements, duplicates and mismatched recipients in `direct_reply_rejects_replaced_or_ambiguous_alerts`.
- [x] **NTF-06** Provide separate WhatsApp and Telegram self-chat checks with an exact marker, a timeout and a review step. Discovery never sends a message.
- [x] **NTF-07** Fixed the oldest-first cutoff that could omit new notifications. On a 50-card snapshot both local toast tests verified the callback with Notification Center initially closed and held open. One initial open-panel pass lost the control before confirmation. The individual retry and the final two-case run passed. No external message was sent.
- [ ] **NTF-08** @Blocked Verify a unique WhatsApp self-chat notification containing `RustBar test`. Confirm the recipient, send only the approved test reply and verify receipt in that chat.
- [ ] **NTF-09** @Blocked Repeat the recipient and delivery check for Telegram Saved Messages. The last live checks for both messengers found zero matching Windows cards.
- [x] **NTF-10** Show a distinct in-product explanation for denied listener access, disabled Windows notifications, an absent card and an unsupported reply field. Verify each failure path without changing Windows settings. `distinct_notification_diagnostics` plus four isolated GPUI previews. No account or system settings changed.

### Boards and daily tools

- [x] **BRD-01** Support up to 12 named boards and 18 widgets per board, with responsive columns, variable spans, drag and drop and one-step layout undo.
- [x] **BRD-02** Preserve legacy six-card layouts. Reflow and persistence are covered by `boards::tests`.
- [x] **BRD-03** Offer ten built-in widgets, shared tasks, a calendar, focus sessions and saved window layout restoration.
- [x] **BRD-04** Search applications, windows, shelf items and commands. Provide keyboard navigation and a local calculator.
- [x] **BRD-05** Keep file references on the shelf and read clipboard history on request. Clear temporary clipboard content on exit from the view.
- [x] **BRD-06** Restore a layout with repeated instances of the same application after a monitor is removed. Check bounds and report unmatched windows. `desktop::restore_duplicate_instances_after_disconnect` uses two native test windows and simulated monitor removal. It checks reversed enumeration, a closed window, and persistence without saved handles.
- [x] **BRD-07** Added [board layout exchange](README.md#boards) with preview, conflict-safe naming, missing widget indicators and an explicit copy action. Tests reject malformed and oversized files before any layout changes.

### Extensions and themes

- [x] **EXT-01** Accept bounded JSON snapshots, six local data sources and opt-in HTTPS services. Reject unsupported fields and invalid values.
- [x] **EXT-02** Execute import-free WebAssembly with memory and fuel limits. Tie approval to the widget ID and SHA-256 digest and revoke it when disabled.
- [x] **EXT-03** Publish and verify the [signed widget catalog](https://github.com/ersinkoc/RustBar/commit/c139502). The online test checked six JSON widgets and three WebAssembly modules.
- [x] **EXT-04** Check for verified updates every six hours when enabled. The packaged test replaced two files, preserved a local edit and revoked the previous WebAssembly grant.
- [x] **EXT-05** Keep up to five earlier managed builds, verify bytes before restoring and pause further updates for the restored widget. File-level tests covered rollback, return to the newer build and tampering.
- [x] **EXT-06** Provide the [Rust SDK](sdk/README.md), starter, generator and host validator. The generated widget ran successfully. Invalid and missing inputs returned exit code 2.
- [x] **EXT-07** Publish the [signed theme catalog](https://github.com/ersinkoc/RustBar/commit/815dc0b) with eight presets. Verify the online signature, tamper rejection and revision floor.
- [x] **EXT-08** Preview, favorite, search, apply and undo themes. Test restoration after a settings round trip, including the previous wallpaper path.
- [x] **EXT-09** Recover from interruption between writing a backup, replacing a widget and saving its receipt. Inject failures at each step and verify a consistent restart. `restart_at_widget_commit_boundaries` covers backup, journal, replacement, receipt and subsequent local edits.
- [x] **EXT-10** Verified the packaged Versions screen with `python scripts/measure-isolated.py --mode history`. Six managed updates from local test fixtures retained five backups. Confirmed rollback, update pause and resume, grant revocation, fresh WebAssembly approval and persistence across restart.
- [x] **EXT-11** Add uninstall with a list of affected boards, pins, approvals and backups. Preserve unrelated files and offer a choice about keeping backups. `removal_checks_impact_and_preserves_neighbors` covers both backup choices, changed files and failed preference writes. Checked the GPUI review screen.
- [x] **EXT-12** Added [pre-install details](README.md#widget-details) with board screenshots, revision notes, compatibility and source links. Verified all nine signed widgets and checked that a changed digest cannot inherit the original artwork or notes.
- [x] **EXT-14** Added a visual signing key fingerprint and complete key and file digests to the verified store review. Changed bytes cannot inherit a verified identity.
- [x] **EXT-13** Scoped publisher keys to a repository identity and inclusive revision ranges. Tested unknown, revoked, cross-publisher and rotated keys. Added [publisher verification](README.md#publisher-verification) with full key and file digests. Only the official publisher is enrolled. Custom catalogs remain manual.

### Developer tools and agents

- [x] **DEV-01** Inspect the selected Git project's current branch, tracked changes and ten recent commits.
- [x] **DEV-02** Run up to four local ConPTY sessions, switch tabs and keep sessions alive while the dock is collapsed. Shell round-trip tests passed.
- [x] **DEV-03** Launch installed Codex and Claude CLIs and display session duration, state and output activity without sending terminal text to the Island.
- [x] **DEV-04** Verified Codex and Claude interactive startup through ConPTY with `cargo test --release --locked console::live_agents::interactive_startup -- --ignored --exact --nocapture`. Both rendered interactive UIs and produced session activity. No input, trust action or model request was sent.
- [x] **DEV-05** Added native and npm Gemini CLI detection, a missing-installation state and agent session tracking. The ConPTY startup probe returned version 0.74.1 from an isolated npm installation without a prompt or sign-in.
- [x] **DEV-06** Added [local usage reports](README.md#provider-usage) for Codex, Claude and Gemini with explicit unknown values for missing data. Checked provider-shaped fixtures and separated terminal byte activity from token and cost displays. No account data is fetched automatically.
- [x] **DEV-07** Added a project-scoped GitHub Actions dashboard with explicit CLI access, run links, refresh and offline states. Switching projects discards stale results.
- [x] **DEV-08** Added [Git worktrees](README.md#git-worktrees) with branch names, paths, locks and per-folder PowerShell sessions. A disposable linked checkout with spaces in its path passed the terminal test and retained its uncommitted file.
- [x] **DEV-09** Added [local Docker inventory](README.md#local-docker-inventory), running-only filtering and missing CLI and unavailable engine states. The read-only integration test returned 77 containers including 15 running. No state-changing operations are exposed.

### Reliability and distribution

- [x] **REL-01** Maintain English and Turkish catalogs with matching keys. The latest package check compared 519 keys. `i18n::translations_match` checks parity.
- [x] **REL-02** Preserve defaults for older settings and save through a temporary file. Covered by `settings::older_settings_keep_defaults`.
- [x] **REL-03** Build one portable Windows x64 ZIP containing the application, examples, documentation and SDK. The local baseline passed package integrity and startup checks.
- [x] **REL-04** Provide an optional MSIX manifest and packaging script. The executable and MSIX are currently unsigned.
- [x] **REL-05** Add Windows CI for formatting, Clippy, locked tests, the SDK starter, signature checks and portable archive contents. Run hardware and account tests separately. `.github/workflows/windows.yml` separates opt-in probes. Local Clippy, locked tests, SDK validation and archive checks passed. The [hosted Windows run](https://github.com/ersinkoc/RustBar/actions/runs/52746156077) passed for 0.3.5. See REL-13.
- [x] **REL-06** Recover a damaged settings file without silently overwriting it. Preserve a diagnostic copy, restore a known-good configuration and test truncated JSON and interrupted writes. `recover_settings_after_truncation_and_interrupted_writes` verifies the diagnostic bytes, previous good settings, staged data and restart. The two-start application test in `scripts/test-recovery.ps1` also passed.
- [x] **REL-07** Test crash recovery in taskbar mode. Force termination on an isolated test desktop, run the recovery path and verify taskbar visibility and work area. `native_tray::tests::isolated_taskbar_crash` passed with a real RustBar process and a synthetic taskbar on a private Win32 desktop. Visibility, lease bounds and work area survived termination and repair.
- [x] **REL-08** Run the portable archive from a clean user profile and a path containing spaces and non-ASCII characters. Verify startup, settings, tray fallback, SDK validation and clean exit. Passed two launches and two recovery starts with `python scripts/measure-isolated.py --mode portable`. The worker used empty profile directories under the existing account on a private desktop. Both tray endpoints belonged to the launched process.
- [ ] **REL-09** @Blocked Obtain a release signing identity and test executable and MSIX trust on a clean Windows machine. Widget catalog signatures cover a separate trust boundary.
- [x] **REL-10** Added the per-user [installer](install.ps1) with stable release discovery, SHA-256 and version checks, update, repair and uninstall. Disposable-profile tests cover damaged downloads and preservation of settings and unrelated files. Run `./scripts/test-installer.ps1` after packaging.
- [x] **REL-11** Added an opt-in [application update channel](README.md#in-app-updates) with a dedicated signing key, resumable downloads, digest verification and single-build rollback. Added bounded executable replacement retries in 0.3.31 and exercised a held Windows file handle. The original 0.3.30 failure did not record an OS error code.
- [ ] **REL-12** @Later Add another language after selecting a target locale. Check plural forms, date formats, keyboard input, clipping and fallback text with a fluent reviewer.

- [x] **REL-13** Verify the hosted workflow and both archive digests. [Run 52746156077](https://github.com/ersinkoc/RustBar/actions/runs/52746156077) passed for commit `8cc3e64`. Artifact 18239164122 matched GitHub SHA-256 `ea304932f71a8bca1036dfc8271eb15b27956d364d5a705ff7d9b6fbba917609`. Its 0.3.5 portable ZIP matched the enclosed SHA-256 `b21bc20bdae00f5e47a332f51370c6533fabd735194fc2f8bf6f2093a1980087`. Publication was skipped on the branch push.

## Product expansion

Work in the order below. Versions are planning targets. See [Barkeep](https://usebarkeep.online/) and its [release notes](https://usebarkeep.online/whats-new) for product inspiration.

### Launcher and quick access

0.4.0

- [x] **LCH-01** Implemented on-demand Launcher tab search and selection for Chrome, Edge and Firefox via Windows UI Automation. See `browser_tabs::tests::supported_processes` and `scoped_results_and_identity`. Titles stay in memory.
- [ ] **LCH-02** @Verify Verify live selection and foreground focus in each browser with duplicate titles, multiple windows, closed tabs and inaccessible controls. The isolated two-page `browser_tabs::tests::fixture_switch` passed in Chrome and Edge. Firefox first-run consent hid the tab strip. Repeat with a provisioned test profile.
- [x] **LCH-03** Implemented on-demand search, previews, copy, six session pins and local removal. See `clips::tests` and [Shelf](docs/screenshots/shelf.png).
- [x] **LCH-04** Added an opt-in five-second [ticker](docs/screenshots/ticker.png) and per-app [unread counts](docs/screenshots/badges.png). Verified expiry, replacement, dismissal, privacy filters and session reset with `feed::tests`. Render all four English layouts with `scripts/preview.ps1 -Feed`.

### AI and developer widgets

0.5.0

- [x] **AID-01** Added per-session opt-in quota sources for Codex app-server, Claude status line or ccstatusline cache, and explicit Gemini bucket snapshots. Token reports remain separate. The live Codex test received a current window. The Claude cache test rejected both stale windows. Gemini imports passed with synthetic data. See [source controls](docs/screenshots/quotas-off.png).
- [x] **AID-02** Added [remaining capacity and reset clocks](docs/screenshots/island-quotas.png) to Agents and the dock. Windows follow provider data, including five-hour and seven-day limits when supplied. Verified 80% and 95% deduplication with `quota::tests::thresholds_once_per_window_and_provider`.
- [x] **AID-03** Added [repository metrics and personal queues](docs/screenshots/insights.png) with original links. Verified the GitHub.com repository, review requests, assigned PRs and assigned issues with `insights::tests::live_github`. Only sample titles appear in the documentation.
- [x] **AID-04** Added 28-day npm charts and three independent status widgets with manual refresh limits and [offline states](docs/screenshots/insights-offline.png). Tested scoped and unscoped packages and the GitHub, npm and Cloudflare feeds with `insights::tests::live_public`.
- [x] **AID-05** Added [local code snippets](docs/screenshots/snippets.png) with title, tag and body search, explicit saves, conflict detection and [color conversion](docs/screenshots/colors.png). See `library::tests` and `color::tests`.

### Bar customization

0.6.0

- [x] **BAR-01** Added a [first-launch and Studio gallery](docs/screenshots/designs.png) with preview, apply and one-step undo. The settings round trip preserves pins, boards and custom layouts in `designs::tests::presets_keep_custom_layout_and_undo_after_restart`.
- [x] **BAR-02** Added [Minimal](docs/screenshots/bar-0.png), [Classic Windows](docs/screenshots/designs-classic.png) and [macOS Style](docs/screenshots/bar-2.png). Classic uses the existing session taskbar mode. The floating style increases the icon lift without changing pointer targets.
- [x] **BAR-03** Added [Developer](docs/screenshots/bar-3.png) and [AI Engineer](docs/screenshots/bar-4.png) controls. Quotas and terminal sessions remain opt-in. Verified the dock layouts with `scripts/preview.ps1 -Designs`.
- [x] **BAR-04** Added [Creator](docs/screenshots/bar-5.png), [Focus](docs/screenshots/bar-6.png) and [Productivity](docs/screenshots/bar-7.png) shortcuts. Rendered with isolated English profiles and sample windows.
- [x] **BAR-05** Added [Gaming](docs/screenshots/bar-8.png) with CPU, NVIDIA load and temperature, mute and the RustBar UI frame meter, and [System Monitor](docs/screenshots/bar-9.png) with CPU and RAM traces. Unsupported sensors show dashes. Verified on Windows with `designs::tests::live_gpu`. Game frame rates are outside the UI meter.
- [x] **BAR-06** Added [five dock shapes](docs/screenshots/shape-4.png) with independent palette, scene and custom wallpaper previews. Verified 150 native region combinations at 100%, 125%, 150%, 175% and 200% with `desktop::dock_form_regions`. Checked visible gaps and controls with `scripts/check-forms.ps1`. Saved appearances can be undone after restart.

### Desktop shortcuts and devices

0.7.0

- [x] **DSK-01** Added the [pull handle](docs/screenshots/pull-grip.png) and a non-activating DWM overlay. Verified the underlying stack, foreground and teardown on release, Escape, cancellation and lost capture using `pull::tests::native_peek_lifecycle` on a private desktop. Physical pointer motion remains a manual check.
- [x] **DSK-02** Added an opt-in [temporary Shelf](docs/screenshots/recent.png) for stable arrivals in Downloads and Screenshots. Verified the native CF_HDROP file path, expiration and dismissal with `recent::tests`. An interactive drop into an external app still needs live confirmation.
- [x] **DSK-03** Added [Bluetooth battery cards](docs/screenshots/batteries.png) and low-charge warnings with rearming. The read-only Windows probe returned six containers with one reported level. Tested the four accessory categories, unavailable values and alert thresholds in `accessory::tests`.
- [x] **DSK-04** Added the [Schedule countdown](README.md#meeting-countdown), dock shortcut and click-to-join links for four providers. Tested local iCalendar files, time zones, changed links, cancellation and expiration. Provider-side admission remains outside the test.
- [x] **DSK-05** Added [Quick Control Center](README.md#quick-control-center) with display, power, app theme, media, per-device audio, microphone and radio controls. Verified live hardware reads and tested radio confirmation logic. Default output selection uses Windows Sound. No live device changes were made.
- [x] **DSK-06** Added [Work Sets](README.md#work-sets) with named layouts, window selection, per-display maps, missing app launch and bounded window discovery. The private desktop fixture launched once, skipped a duplicate and matched the original bounds after a saved layout round trip. The disconnected display and duplicate instance tests also passed.

### Daily widget catalog

0.8.0

- [x] **WGT-01** Added opt-in [Screen Time](README.md#screen-time) with hourly and weekly charts, per-app filters, pause, exclusions, confirmed clear and 7/30/90-day retention. Verified local persistence, idle and sleep gaps, week boundaries, deletion and exclusion rules using isolated data.
- [x] **WGT-02** Added [System Pulse](README.md#system-pulse) with four built-in widgets, a reusable board preset, optional HTTPS timing and a masked IP lookup. Verified all 32 logical CPU readings, the top four working-set groups, layout exchange, response parsing and cancellation state.
- [x] **WGT-03** Added [Daily Planner](README.md#daily-planner) with seven-day habit check-ins, daily priorities, overnight work schedules, and a 30-day bills and renewals view. Tested streaks, date changes, short months, leap years, payment state and layout privacy.
- [x] **WGT-04** Added [World Time](README.md#world-time) with local and saved IANA clocks, shared shifts and year progress. Verified 23-hour and 25-hour dates, different DST change weeks, a 45-minute offset, split overnight windows, leap years and board export privacy.
- [x] **WGT-05** Added [Tools](README.md#utilities) with nine unit categories, a session-only Unicode word counter and timed Keep Awake. Verified native expiry and early cancellation.
- [x] **WGT-06** Added passive camera and microphone status and a two-step clear action on Shelf. See `privacy_indicators_follow_independent_inputs` and `reject_stale_clear_without_touching_windows`.
- [x] **WGT-07** Added [water and break reminders](README.md#reminders) with local quiet hours, focus and notification suppression, independent intervals and no backlog on resume.
- [x] **WGT-08** Added [Markets](README.md#markets) with dated reference rates, crypto trade timestamps, editable watchlists and local exchange schedules including 2027 calendar exceptions.
- [x] **WGT-09** Published the [Daily collection](docs/DAILY-COLLECTION.md) in signed catalog revision 2 with eight native destinations, three runnable SDK recipes, data disclosures and offline previews.
- [x] **WGT-10** Linked the [staged update indicator](docs/screenshots/update-badge.png) to Updates in both dock layouts. Render with `scripts/preview.ps1 -Shelf`.

### Interactive website

After 0.8.0

- [ ] **WEB-01** @Later Build an interactive dock demo with hover magnification and expandable Activity Island using labeled sample data.
- [ ] **WEB-02** @Later Preview themes and ready-made layouts in a live gallery with drag-and-drop widget placement.
- [ ] **WEB-03** @Later Provide ten interactive widget demos including a functioning Pomodoro timer and task list.
- [ ] **WEB-04** @Later Publish a feature comparison distinguishing released functionality, previews and future work.

## Verification notes

The baseline was reviewed against the local code, [README](README.md), [tray guide](TRAY.md), [plugin guide](PLUGINS.md) and available test results. The default application suite passed 90 tests with 52 ignored entries. The hidden-window Island and taskbar region tests passed separately, along with three compositor clock tests. The SDK workspace passed two tests. Ignored entries include interactive probes, helpers and a fixture generator. Their count is independent of the open work above.

Run these from the source checkout for a routine update.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --release --locked
cargo test --locked --manifest-path sdk/Cargo.toml --workspace
.\scripts\roadmap.ps1 -Check
```

See [optional integration tests](README.md#optional-integration-tests) for targeted Windows checks. Record the OS build, client version or hardware where relevant, the action exercised and the observed result. A sample screenshot validates layout only. Never infer live delivery from a fixture, or real device transitions from simulated input.

## Live 4K check

The 0.3.19 release check ran six 12-second passes on the same 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. Both displays were verified at 60 Hz afterwards. We ran the two builds in opposite orders, then sampled marked output with Desktop Duplication. CPU readings bracket each run. Late means above 12.5 ms. The band is 100–120 ms in the previously identified 593.75 ms period on this boot. All times are in milliseconds.

| Build | Mode | CPU % | Median VBlank | Calls | p95 | Peak | Late | In band | Unseen |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.18 | native | 53/35 | 8.335 | 1439 | 8.60 | 21.74 | 4 | 4 | — |
| 0.3.19 | native | 49/25 | 8.325 | 1439 | 8.71 | 17.96 | 5 | 5 | — |
| 0.3.19 | native | 17/31 | 8.327 | 1440 | 8.62 | 15.56 | 4 | 4 | — |
| 0.3.18 | native | 19/54 | 8.332 | 1440 | 8.84 | 15.16 | 4 | 3 | — |
| 0.3.19 | marked | 30/28 | 8.335 | 1436 | 8.85 | 20.25 | 9 | 8 | 3 |
| 0.3.18 | marked | 20/31 | 8.343 | 1440 | 8.67 | 16.47 | 3 | 3 | 3 |

0.3.19 unobserved IDs — 443, 481, 723

0.3.18 unobserved IDs — 105, 481, 960

All three missing 0.3.19 markers reached paint. A missing marker does not establish a physical drop. The native passes recorded one more late interval in 0.3.19 than 0.3.18 across the same number of callbacks. With variable host load these results cannot establish a fix or isolate the source of the delays.

## Adaptive rendering

### Smart performance mode

0.3.41

- [x] **SPM-01** Implemented foreground client coverage against physical monitor bounds with shell and RustBar exclusions. See `fullscreen::tests::physical_coverage` for partial, negative-origin and spanning cases.
- [ ] **SPM-02** @Verify Dock and taskbar overlay suspension, notification suppression, meter pause and tray resume are implemented. The [isolated desktop checks](docs/SMART-TIMING.md) passed for both modes with a test window. Verify foreground behavior with real fullscreen games and video.
- [ ] **SPM-03** @Verify Both display roles, one-pixel partial coverage and spanning windows passed on an isolated desktop using two physical 4K monitors at 100% scale. Mixed DPI and hardware changes still need live verification.
- [x] **SPM-04** Added 15, 30 and 60 second idle thresholds and a five-second routine redraw interval. Measured eight injected wake requests through render entry on each of two builds. See [measurements](docs/SMART-TIMING.md).
- [x] **SPM-05** Added an optional Windows battery saver policy for motion and audio meters. Tested preference combinations and the native no-battery state. The test PC has no battery.
- [x] **SPM-06** Registered for session lock and unlock, suspended dock and strip rendering and reset the notification baseline. Tested both overlay modes with simulated Windows messages on a private desktop.

## Local transfer

### RustBar Drop

0.3.42

- [x] **DRP-01** Added explicit private IPv4 sessions with embedded browser assets. Disconnect, timeout, lock and exit stop the listener.
- [x] **DRP-02** Added single-use two-minute QR invitations and tested a QR decode, pairing request and replay rejection over loopback.
- [x] **DRP-03** Show the requesting browser platform and address, require desktop approval and support disconnect. Compare both six-digit codes.
- [x] **DRP-04** Added TLS 1.3 and a fresh session certificate. Documented [browser verification and trust limits](docs/DROP.md). Tested with a certificate-pinned local client.
- [x] **DRP-05** Receive into a selected NTFS folder through temporary files. Verified collision-safe finalization and cancellation cleanup.
- [x] **DRP-06** Share only selected files for explicit browser downloads. Verified download bytes and removal of access.
- [x] **DRP-07** Queue multiple items with per-file cancellation, failure indicators and browser retry. Tested partial cancellation and a successful retry.
- [x] **DRP-08** Added explicit text and link sharing in both directions. No automatic clipboard reads or link launches.
- [x] **DRP-09** Drag from Shelf to the Drop target and add completed incoming files to Shelf.
- [ ] **DRP-10** @Verify Added individual and total progress to Activity Island and tested Edge mobile layouts. Verify QR trust, offline transfers and completion on physical Android and iOS devices.

### Liquid Glass materials

Material studio starts in 0.3.43.

- [x] **GLS-01** Added seven swatches and a live [Material studio](docs/screenshots/materials.png) in Customize. Kept the original three saved surface indices.
- [x] **GLS-02** Implemented scene-space refraction with a rounded bevel, bilinear sampling and a live [Coast preview](docs/screenshots/glass-clear.png). The source is the selected RustBar scene or custom wallpaper.
- [x] **GLS-03** Added three edge widths and checked straight edge bounds at 100%, 125%, 150% and 200% in geometry tests.
- [x] **GLS-04** Added optional two-color edge highlights to the four glass finishes.
- [x] **GLS-05** Follow the pointer with spring-based edge lighting. Center it when motion is disabled.
- [x] **GLS-06** Added adaptive scene tint and a fixed palette option. Tested bright backgrounds and color changes with contrasting inputs.
- [x] **GLS-07** Separated Clear, Soft and Deep blur from tint and opacity. Verified the opaque Windows fallback and the enabled preview in a disposable profile.
- [ ] **GLS-08** @Later Measure GPU cost and frame timing at 4K and 120 Hz against the current renderer. Provide a lower-cost fallback.
