# Frame pacing · 0.3.7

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
| Dock magnification | 0.3.6 | 0.644 | 0.901 | 0 | 2 | 2 |
| Dock magnification | 0.3.7 | 0.599 | 0.873 | 0 | 6 | 6 |
| Island expansion | 0.3.6 | 1.331 | 1.962 | 0 | 8 | 8 |
| Island expansion | 0.3.7 | 1.249 | 1.859 | 0 | 9 | 9 |
| Island page changes | 0.3.6 | 1.106 | 1.643 | 2 | 8 | 10 |
| Island page changes | 0.3.7 | 1.093 | 1.566 | 4 | 6 | 10 |

## Where the frame budget went

Start delay measures the time between the scheduled slot and entering the UI
callback. It includes the timer, worker scheduling and UI dispatch. A late start
here means the deadline had already passed when drawing began. The last column
counts draws that consumed over 8.33 ms on their own.

| Interaction | Build | Start delay p95 ms | Start delay p99 ms | Late starts | Long draws |
| --- | --- | ---: | ---: | ---: | ---: |
| Dock magnification | 0.3.6 | 1.347 | 2.871 | 0 | 0 |
| Dock magnification | 0.3.7 | 1.411 | 4.635 | 2 | 1 |
| Island expansion | 0.3.6 | 1.580 | 3.764 | 4 | 0 |
| Island expansion | 0.3.7 | 1.798 | 4.095 | 5 | 0 |
| Island page changes | 0.3.6 | 1.543 | 4.678 | 3 | 3 |
| Island page changes | 0.3.7 | 1.465 | 3.367 | 3 | 1 |

## Worker wake and foreground dispatch

The 0.3.7 measurements record when the dedicated clock woke. The first column
includes time spent waiting for a worker or for a previous slot to finish.
The second captures the delay between that timestamp and the UI callback.
Both show the 99th percentile at 120 Hz. The final column is a separate
60 Hz run of the same executable with 480 slots per scene and a 16.67 ms
deadline. The control is excluded from all 120 Hz totals.

| Interaction | Wake p99 ms | Dispatch p99 ms | 60 Hz misses / 480 |
| --- | ---: | ---: | ---: |
| Dock magnification | 3.785 | 1.305 | 0 |
| Island expansion | 2.656 | 2.417 | 0 |
| Island page changes | 2.078 | 1.089 | 0 |

## Interpretation

At the 120 Hz target, 0.3.6 missed 20 deadlines and 0.3.7 missed
25 out of 4,320. Of the late draws on 0.3.7, the worker returned after
the deadline in 3 cases. In 7
more cases the deadline passed before the UI callback started. A late start
does not identify the cause of the delay. Host load, Windows scheduling and
the synthetic benchmark itself can contribute. Repeat on an idle machine
with a native 120 Hz display before drawing conclusions about presentation.


## Clock control

The shipping app uses GPUI display callbacks. The forced workload in the
visual build used a pool task per slot on 0.3.6 and a dedicated deadline
worker on 0.3.7. The change in missed deadlines includes both application
and measurement changes. A separate 0.3.7 run restores the earlier pool
timer on the same binary. It is excluded from all paired totals.

| Original pool clock on 0.3.7 | Median ms | p95 ms | Misses / 480 |
| --- | ---: | ---: | ---: |
| Dock magnification | 0.603 | 0.817 | 0 |
| Island expansion | 1.240 | 1.846 | 0 |
| Island page changes | 1.087 | 1.601 | 0 |

## Reproduction

Run `python scripts/island-report.py --pacing` to replay the [raw trace](benchmarks/pacing-0.3.7/traces.json.gz).
To replace it, build both versions with `cargo build --release --locked --features visual-tests`
and run `./scripts/compare-island.ps1 -Pacing -Before <0.3.6.exe> -After <0.3.7.exe>`.
This is a CPU scheduling test. It does not record physical scanout or GPU presentation.

