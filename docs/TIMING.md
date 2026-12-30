# Frame timing · 0.3.6

Both versions used the same six Windows app pins. No pinned app was launched.

Windows 10.0.26300.0 · AMD Ryzen 9 9950X3D 16-Core Processor · NVIDIA GeForce RTX 5080 · 60 Hz

Each build ran three times on a private Win32 desktop. Each run warmed up for
three seconds, then requested 480 slots per interaction at 120 Hz. The tables pool
1,440 slots per interaction per build. Draw times cover the state change and forced
GPUI draw on the UI thread. A miss is a skipped slot or a draw finishing after
its absolute 8.33 ms deadline, including scheduling delay. These timings do not
measure physical presentation at 120 Hz. The desktop had no user applications.

| Interaction | Build | Median ms | p95 ms | Skipped | Late | Total misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Dock magnification | 0.3.5 | 0.656 | 0.894 | 0 | 3 | 3 |
| Dock magnification | 0.3.6 | 0.652 | 0.929 | 0 | 4 | 4 |
| Island expansion | 0.3.5 | 1.363 | 1.888 | 0 | 4 | 4 |
| Island expansion | 0.3.6 | 1.331 | 1.825 | 0 | 7 | 7 |
| Island page changes | 0.3.5 | 1.133 | 1.617 | 0 | 2 | 2 |
| Island page changes | 0.3.6 | 1.111 | 1.574 | 0 | 4 | 4 |

## Where the frame budget went

Start delay measures the time between the scheduled slot and entering the UI
callback. It includes the timer, worker scheduling and UI dispatch. A late start
here means the deadline had already passed when drawing began. The last column
counts draws that consumed over 8.33 ms on their own.

| Interaction | Build | Start delay p95 ms | Start delay p99 ms | Late starts | Long draws |
| --- | --- | ---: | ---: | ---: | ---: |
| Dock magnification | 0.3.5 | 1.143 | 3.617 | 3 | 0 |
| Dock magnification | 0.3.6 | 1.251 | 2.867 | 4 | 0 |
| Island expansion | 0.3.5 | 1.416 | 4.458 | 2 | 0 |
| Island expansion | 0.3.6 | 1.392 | 3.430 | 2 | 0 |
| Island page changes | 0.3.5 | 1.369 | 2.428 | 2 | 0 |
| Island page changes | 0.3.6 | 1.301 | 4.051 | 4 | 0 |

## Worker wake and foreground dispatch

Only 0.3.6 records the instant the background wait returns. The first column
includes time spent waiting for a worker or for a previous slot to finish.
The second captures the delay between that timestamp and the UI callback.
Both show the 99th percentile at 120 Hz. The final column is a separate
60 Hz run of the same executable with 480 slots per scene and a 16.67 ms
deadline. The control is excluded from all 120 Hz totals.

| Interaction | Wake p99 ms | Dispatch p99 ms | 60 Hz misses / 480 |
| --- | ---: | ---: | ---: |
| Dock magnification | 2.588 | 1.020 | 0 |
| Island expansion | 2.090 | 1.617 | 0 |
| Island page changes | 3.497 | 1.223 | 0 |

## Interpretation

At the 120 Hz target, 0.3.5 missed 9 deadlines and 0.3.6 missed
15 out of 4,320. Of the late draws on 0.3.6, the worker returned after
the deadline in 8 cases. In 2
more cases the deadline passed before the UI callback started. A late start
does not identify the cause of the delay. Host load, Windows scheduling and
the synthetic benchmark itself can contribute. Repeat on an idle machine
with a native 120 Hz display before drawing conclusions about presentation.


## Reproduction

Run `python scripts/island-report.py --timing` to replay the [raw trace](benchmarks/timing-0.3.6/traces.json.gz).
To replace it, build both revisions with `cargo build --release --locked --features visual-tests`
and keep separate executables. Run `./scripts/compare-island.ps1 -Timing -Before <0.3.5.exe> -After <0.3.6.exe>`.
The order reverses in the middle pair. No late samples are discarded.

