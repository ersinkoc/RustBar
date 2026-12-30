# Activity Island performance · 0.3.4

Windows 10.0.26300.0 · AMD Ryzen 9 9950X3D 16-Core Processor · NVIDIA GeForce RTX 5080 · 60 Hz

Each build ran three times on a private Win32 desktop. Each run warmed up for
three seconds, then requested 480 slots per interaction at 120 Hz. The tables pool
1,440 slots per interaction per build. Draw times cover the state change and forced
GPUI draw on the UI thread. A miss is a skipped slot or a draw finishing after
its absolute 8.33 ms deadline, including scheduling delay. These timings do not
measure physical presentation at 120 Hz. The desktop had no user applications.

| Interaction | Build | Median ms | p95 ms | Skipped | Late | Total misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Dock magnification | 0.3.3 | 0.391 | 0.571 | 0 | 1 | 1 |
| Dock magnification | 0.3.4 | 0.387 | 0.524 | 3 | 5 | 8 |
| Island expansion | 0.3.3 | 1.910 | 2.621 | 1 | 11 | 12 |
| Island expansion | 0.3.4 | 1.095 | 1.528 | 0 | 3 | 3 |
| Island page changes | 0.3.3 | 1.109 | 1.877 | 0 | 3 | 3 |
| Island page changes | 0.3.4 | 0.903 | 1.315 | 0 | 3 | 3 |

## Reproduction

Run `python scripts/island-report.py` to read the [archived trace](benchmarks/island-0.3.4/traces.json.gz).
Each frame stores phase, slot, relative start and draw duration in nanoseconds.
The archive contains build hashes and timestamps. The ZIP uses the standard
release binary. Measurements use a separate locked build with visual-tests enabled.

From a source checkout, keep a copy of each locked visual-tests executable and run
`./scripts/compare-island.ps1 -Before <0.3.3.exe> -After <0.3.4.exe>` in PowerShell 7.
The runner checks both versions and alternates the order across three pairs.
The script replaces the recorded archive. Timing can vary with CPU frequency,
GPU load and desktop activity.

## Display validation

With Windows set to two 3840 × 2160 displays at 96 DPI, the private-desktop
test launched the packaged application four times. Each arrangement was sampled
three times. The expected client positions on this machine were as follows.

| Dock | Edge | Dock origin | Strip origin |
| --- | --- | --- | --- |
| First display | Top | 1380, 10 | 5235, 8 |
| First display | Bottom | 1380, 2034 | 5235, 2054 |
| Second display | Top | 5220, 10 | 1395, 8 |
| Second display | Bottom | 5220, 2034 | 1395, 2054 |

The dock measured 1080 × 68 and the secondary strip 1050 × 50 physical pixels.
The test calculates expected positions from the current work areas. Run
`python scripts/measure-isolated.py --mode displays` after packaging with at
least two monitors. The test leaves Windows primary display and scale unchanged.

Layout tests separately model removal, reconnection, primary reassignment and
100–200% scaling. The hidden native window test checks both dock edges and
the unused region after collapsing the Island. A physical cable change at
mixed DPI remains open in WIN-09.
