# RustBar releases

## Prepare a patch

Advance the patch for each small development increment. From PowerShell 7 at the repository root, run `./scripts/version.ps1 -Patch` once. Use `-WhatIf` to preview. The script checks the existing versions before writing the application and SDK manifests, both lockfiles, MSIX identity and roadmap. Historical benchmark versions stay fixed.

Keep code, test fixtures, release notes and screenshots in English. Use `./scripts/preview.ps1` for fresh English renders. Review them for private information before copying selected PNGs to `docs/screenshots`. The English and Turkish catalogs must keep matching keys.

## Check the candidate

```powershell
$version = ./scripts/version.ps1
./scripts/version.ps1 -Tag "v$version"
./scripts/roadmap.ps1 -Check
./packaging/portable.ps1
./scripts/check-package.ps1
python scripts/measure-isolated.py --mode portable
```

The optional private desktop check uses Windows, Python and PowerShell 7. It extracts the ZIP into a new directory containing spaces and a Greek character, runs the packaged SDK starter and checks two launches without Explorer. It redirects profile folders for the child process. This does not create a Windows account.

With multiple displays connected, run `python scripts/measure-isolated.py --mode displays` after packaging. This opens a disposable desktop with the current monitor geometry and exercises the packaged dock at both edges of each monitor. See the [Island and display report](ISLAND.md) for reproduction steps and scope.

### Work Sets

Run the following on Windows from the repository root with the default Cargo target directory. The disposable fixture runs only when the private benchmark flag is present. The test verifies a fresh process, duplicate suppression, serialization and actual window coordinates without launching personal applications.

```powershell
cargo build --locked --release --example work_set_fixture
python scripts/measure-isolated.py --mode work-sets
cargo test --locked --release desktop::restore_duplicate_instances_after_disconnect -- --ignored --exact
```

### Transparent captures

After `./scripts/preview.ps1`, run `./scripts/check-island-png.ps1 -Directory target/previews` to check the exported alpha channel. Copy the reviewed Island PNGs into `docs/screenshots`. The renderer uses the real Win32 region, clears hidden RGB and alpha values, and preserves each visible pixel. To export the silent animated preview from the same raw frames, use FFmpeg with animated WebP support.

```powershell
$size = Get-Content target/island-size.txt
ffmpeg -f rawvideo -pixel_format rgba -video_size $size -framerate 24 -i target/island.rgba -vf fps=12 -loop 0 -c:v libwebp_anim -quality 84 -compression_level 3 target/island-motion.webp
```

After packaging, `python scripts/measure-isolated.py --mode transparency` checks the actual window region at both edges in compact and wide layouts. This requires a display with at least 850 logical pixels of dock space.

### Timing and recovery checks

Run `python scripts/measure-isolated.py --mode history` after packaging. This opens Versions on a private desktop, exercises six local managed updates and checks the five-backup limit, rollback, update controls and fresh approval after restart.

Run `./scripts/compare-island.ps1 -Pacing -Before <0.3.6.exe> -After <0.3.7.exe>` with visual builds to reproduce the [forced workload](PACING.md). For [native callbacks](NATIVE.md), use a two-monitor setup with the secondary already running at 120 Hz. Close the dock and run `./scripts/check-refresh.ps1 -Binary target/rustbar-visual.exe`. The probe leaves display settings unchanged and writes samples under the printed output directory. Hosted CI only replays recorded measurements.

Use `./scripts/compare-island.ps1 -Timing -Before <0.3.5.exe> -After <0.3.6.exe>` with two **visual-tests** builds. Keep other docks closed. This runs the paired six-pin test plus a separate 60 Hz check. See [frame timing](TIMING.md) for what the counters measure. A scheduled draw is not evidence that a display presented it.

The following Windows checks use disposable fixtures. The meeting test launches two local forms and never opens a conferencing service. The layout test uses hidden windows for the same executable and supplies the monitor inventory directly.

```powershell
python scripts/measure-isolated.py --mode meetings
cargo test --release --locked desktop::restore_duplicate_instances_after_disconnect -- --ignored --exact
```

## Dashboard and presentation checks

Run `./scripts/preview.ps1 -Dashboard` on a 4K desktop. Test builds set the GPUI scale for each sample without changing Windows settings. The check compares the actual render target with the requested physical dimensions. It requires the Search, Studio and Close controls to be fully inside the logical viewport with no overlap and a minimum size of 32 logical pixels per axis.

Run `python scripts/build-dxgi.py` from the source checkout after fetching locked dependencies. The script creates an isolated project and renderer copy under target. With the second display already at 120 Hz, run `./scripts/check-refresh.ps1 -Binary target/rustbar-dxgi.exe`. The output directory contains callback timestamps, vertical blank waits and DXGI counters. Keep the 0.3.8 replay data separate from new captures. See [presentation measurements](PRESENTATION.md).

## Secondary output and virtual desktops

For a fresh hardware run, use a 4K secondary output already at 120 Hz and 100% scaling. Close other docks. In a Visual Studio x64 developer shell, run the following from the source checkout.

```powershell
./scripts/preview.ps1 -Overview
cl.exe /nologo /EHsc /std:c++17 /O2 /W4 /Fe:target/output-reader.exe /Fo:target/output-reader.obj scripts/output-reader.cpp
./scripts/check-refresh.ps1
./scripts/check-refresh.ps1 -ObserveOutput
```

For 0.3.10, keep `paint.csv` from the marked run with `native.csv`, `blank.json` and `output.csv`. The two callback files are archived as `native.csv` and `marked.csv`, with matching JSON files for vertical blank timing. Replay both versions with `python scripts/interval-report.py`. Use `./scripts/preview.ps1 -Launcher` to check the launcher and the simulated shell fallback. The fallback fixture does not exercise a second OS build.

The optional reader uses DXGI Desktop Duplication on the secondary output. Only marker IDs, timing and accumulation counts are written. No image is saved. The two commands print their trace directories. See [output verification](OUTPUT.md).

After packaging, `cargo run --release --locked --example desktop_check` reads desktop count and index. Add `-- --switch-test` only for an attended run with permission to switch desktops. Use 100% scaling, enough room for a 1220 × 650 panel and at most three existing desktops. The test creates a temporary desktop and window, launches the packaged executable in a fresh profile and checks the actual pin, move, switch, focus and return controls. One native click temporarily moves the pointer to the test preview, provided the target belongs to the packaged process. The test leaves a temporary desktop intact if another visible window appears there.

## Paired clock comparison

The Windows backend is a local Apache-2.0 copy of `gpui_platform_windows` 0.3.0. See the [patch notes](../vendor/gpui_platform_windows/RUSTBAR.md). Keep the pinned crate version and license together. When upgrading, review the platform clock and remove the patch when upstream provides equivalent behavior.

Run `./scripts/preview.ps1 -Player` for the English media screenshots. The optional `--visual-reel --player-reel` flags with `--media --visual-media --visual-test --standalone --no-audio --no-downloads` write a silent 252-frame RGBA sequence to target. Run this in a fresh LOCALAPPDATA profile.

For the clock check use two locked visual builds and the output reader described above. Keep the secondary output at 120 Hz during the comparison. Run `./scripts/check-refresh.ps1 -Binary <exe>` with the old and new binaries, then use `-ObserveOutput` in reverse order. Reverse the entire sequence on a second pass. Record the SHA-256 digest and machine load before and after each run. See the [paired report](CLOCK.md). Run `python scripts/clock-report.py` to validate the samples offline.

`cargo test --release --locked console::live_agents::interactive_startup -- --ignored --exact --nocapture` checks the two installed terminal interfaces without sending a prompt. `cargo test --release --locked packaged::tests::installed_icons -- --ignored --exact` requires Calculator and Clock. The separate `packaged::tests::relaunch` test opens and closes real windows twice. Only run it in an attended session with those applications closed and permission to launch them.

## Frame delivery and Shell operations

In 0.3.12, `--bench-native` writes `pipeline.csv` in the same trace directory. It records performance counter ticks at the clock wake, message post or merge, dispatch, frame request and renderer entry and return. Use a single visible RustBar window. Never print diagnostic text from a paint callback. Redirected console output can block the UI thread. Run `python scripts/pipeline-report.py` to replay the [archived checks](PIPELINE.md).

Run `./scripts/preview.ps1 -Island` to generate the English previews. For an isolated two-window progress fixture run `cargo test --locked --release operations::independent_shell_windows -- --ignored --exact`. It creates two off-screen progress windows, ends one early and advances the other to 100%. The real Shell copy test uses `./packaging/test-copy.ps1`. The fixture cannot prove Windows exposes independent controls for every grouped operation.

## Publish from GitHub Actions

Pull requests and pushes to main run Windows verification. Changes to implementation, SDK, examples, assets, translations, packaging or workflows require a newer version than the base revision. A manual run builds a candidate without publishing it. The Windows job checks installation, checksum rejection, repair, repeat runs and uninstall in disposable profiles under Windows PowerShell and PowerShell 7. The Windows job keeps the verified portable ZIP and SHA-256 sidecar as one workflow artifact for 14 days.

After review, push a tag named `vMAJOR.MINOR.PATCH` pointing to the tested commit on main. The tag must match the package version. Only a tag push starts the publishing job. That job downloads the Windows artifact, checks its digest and tag commit, then creates a GitHub Release with generated notes. The release job extracts install.ps1 from that exact ZIP and publishes it alongside its SHA-256 file. It never rebuilds the binary. The workflow does not overwrite existing releases.

The portable executable is unsigned. The SHA-256 file detects changes to the archive. Widget and theme signatures cover their respective catalogs. Keep account, device and interactive desktop tests outside unattended CI.

## Application update channel

Only the tag signing step receives the dedicated Actions secret `RUSTBAR_UPDATE_KEY`. It must match `packaging/update-public.hex`. The plugin key is separate. The Windows job signs the exact UTF-8 manifest payload with ECDSA P-256 and SHA-256 and verifies both positive and negative cases using the built executable. The release job compares the manifest digest with the executable extracted from the tested ZIP before publishing `RustBar-update.json` and `rustbar.exe`. This signature authenticates the update manifest. The executable has no Authenticode signature.

For local verification use `./packaging/sign-update.ps1 -Binary target/release/rustbar.exe -Version (./scripts/version.ps1) -OutputPath target/RustBar-update.json` on the signing workstation and run `./scripts/test-update.ps1`. Never include private signing material in a checkout or build artifact.

Use `./scripts/preview.ps1 -Taskbar` for English expanded and collapsed renders and `python scripts/measure-isolated.py --mode transparency` for independent native region checks on the packaged window.

## Live shell coverage

After packaging, close other RustBar instances. Run `./scripts/test-live-glass.ps1 -Binary target/release/rustbar.exe` on a wide primary display with a visible Windows taskbar at the bottom. The attended probe briefly displays two color swatches and an English dashboard on the input desktop. It verifies the swatches above Explorer, checks both wings with WindowFromPoint and GetPixel, changes their color and checks the strip for bleed. It samples four corners and the panel center. It does not synthesize a click or save desktop images. Use `python scripts/measure-isolated.py --mode transparency` for fallback placement without Explorer.

## Board and project checks

Use `./scripts/preview.ps1 -Import` and `./scripts/preview.ps1 -Reuse -Worktrees` to generate the English preview screens from synthetic data. Run `cargo test --locked --release board_file::tests` for layout exchange and `cargo test --locked --release workbench::worktree_terminal -- --ignored --exact` to exercise PowerShell in a disposable linked Git worktree with an uncommitted file.

## Timing controls and Docker

Replay `python scripts/phase-report.py` from the repository root. Compile the optional x64 control using the command in `scripts/clock-control.cpp`. Its phase is specific to the original capture. The probe temporarily runs one thread per alternate logical processor in 40 ms bursts. It makes no system-wide scheduling changes. Redirect the CSV into a new local file and check the exit code before analysis. The control requires a 10 MHz performance counter.

`./scripts/preview.ps1 -Docker` uses English fixture data. `cargo test --locked --release docker::tests::local_engine -- --ignored --exact --nocapture` reads local Docker state and prints aggregate counts only.

## Widget screens and agents

Run `./scripts/preview.ps1 -StoreBoards` at 100% scale for the two reference boards. Inspect and copy catalog-data.png and catalog-wasm.png to docs/screenshots and rebuild before running `./scripts/preview.ps1 -Store`. Store detail tests verify the signed digest for each of the nine bundled cards and exercise changed and third-party data. The agent chart uses synthetic terminal activity.

With Gemini CLI on PATH, run `cargo test --locked --release console::gemini_startup -- --ignored --exact --nocapture`. The test requests a version string without sending a prompt. Replay the scheduler report with `python scripts/scheduler-report.py`. Only aggregate kernel sample counts accompany the application timing traces. Keep raw Windows profiles local.

## Actions and transfer history

Use `./scripts/preview.ps1 -Actions` for the English workflow fixture and `./scripts/preview.ps1 -Island -Reuse` for the transfer trace. The fixture never contacts GitHub. With the GitHub CLI signed in, run `cargo test --release --locked actions::tests::live -- --ignored --exact` for a read-only check on RustBar. The timing report runs offline with `python -X utf8 scripts/governor-report.py`. Do not stop services in automated tests.

## Scheduling group controls

Run `python -X utf8 scripts/groups-report.py` to replay the archive. Build the x64 clock probe as described in its source. Capture stdout from separate processes in the order plain, capped, self, self, capped, plain. Each invocation accepts one mode argument. Discard incomplete captures and require a successful exit. The predicted phase depends on the boot. No administrator access is required.

For the isolated rendering benchmark, set RUSTBAR_PIN_FIXTURE to 1 and RUSTBAR_HZ to 120 and use `python scripts/measure-isolated.py --mode motion --reuse` with each visual build copied to target/rustbar-bench.exe. Save target/measure/motion/motion.csv between passes. This tests drawing deadlines independently of display refresh.

With one physical display and a portable build, `python scripts/measure-isolated.py --mode missing-display` checks startup at both edges with a saved secondary monitor preference. Use the existing displays mode with two or more monitors. Neither mode changes display settings.

## Usage and callback handoff

Run `./scripts/preview.ps1 -Usage` for the synthetic report, then `./scripts/preview.ps1 -Island -Reuse` for the PTY sample. Validate imports with `cargo test --release --locked usage::tests`. Replay the archived CPU comparisons and frame markers offline with `python -X utf8 scripts/handoff-report.py`. The placement experiment restricted only a disposable benchmark process. Release builds do not set processor affinity.

## Wake and publisher checks

Run `python -X utf8 scripts/wake-report.py` from the repository root to verify the recorded comparisons and the 40 earlier missing markers. Raw Windows traces and the local threads.txt file are excluded from the archive. Run `cargo test --locked --release -p gpui_platform_windows --lib -- clock_wait_tests vsync::tests` for message handoff and timing checks. Run `./scripts/preview.ps1 -Store` to capture both the widget and fingerprint views from the signed bundled catalog. The publisher tests exercise unknown and revoked keys, cross-publisher rejection and revision boundaries.

Use `./scripts/check-refresh.ps1 -Binary target/rustbar-visual.exe -EventClock` to opt in on a prepared 4K 120 Hz secondary. Repeat without the switch for the default and with `-ObserveOutput` for the separate marked test. Compare multiple runs in both orders. The script does not change display settings.

## Frame timing panel

Build a visual fixture with `./scripts/preview.ps1 -Island`. Verify both clock paths with `python scripts/measure-isolated.py --mode meter`. This opens each meter on a private desktop and verifies that the count stops changing after the timed sample. The English preview replays the callback timestamps in examples/frame-sample.json. Replay the separate native and marked comparisons with `python -X utf8 scripts/pacing-clock-report.py`. The event ownership stress test is part of the Windows platform clock tests.
