# RustBar 0.3.1 performance measurements

Run `./scripts/measure.ps1` from a source checkout in PowerShell 7, then `python scripts/report.py`. Results are local observations from an instrumented locked release build with the `visual-tests` feature. Each case uses a fresh profile with Orbit, standalone tray, audio monitoring and downloads disabled. Other desktop activity can affect timing.

Windows 10.0.26300.0 · AMD Ryzen 9 9950X3D 16-Core Processor · 32 logical processors.

NVIDIA GeForce RTX 5080 · 3840 × 2160 · 60 Hz.

- Visible · 2026-12-30T11:22:25.2513565Z · SHA-256 `76FDBC72499B16BDD73146484B8553C364B1C5308D9C418626C87F050D56C83A`
- Hidden · 2026-12-30T11:06:56.7614545Z · SHA-256 `76FDBC72499B16BDD73146484B8553C364B1C5308D9C418626C87F050D56C83A`
- Motion · 2026-12-30T11:12:13.3061561Z · SHA-256 `76FDBC72499B16BDD73146484B8553C364B1C5308D9C418626C87F050D56C83A`

The recorded **visible** dock ran on a noninteractive Win32 desktop. The dock
was fully expanded to normal dock height, with no user windows on that desktop.
The **hidden** dock and **motion** trace ran on the interactive desktop. Window
count, composition and scheduling can differ. These figures evaluate the idle
target separately. They do not measure the effect of hiding the dock in isolation.

Two earlier visible runs on the interactive desktop ended before five minutes.
One recorded a GPUI reentrant borrow during input. The other ended without a
diagnostic. Neither contributes samples to the tables. The release includes a
tick deferral fix with a separate GPUI regression test.

To repeat the recorded configuration, run these from the source checkout.

```powershell
./scripts/measure.ps1 -Mode hidden
./scripts/measure.ps1 -Mode motion -Reuse
python scripts/measure-isolated.py --mode visible --reuse
python scripts/report.py
```

## Idle

After 15 seconds of warm-up, sample the process every five seconds for five minutes.
CPU is process time divided by wall time and logical processor count. The target is below
0.5%. Memory is the mean in MiB. GPU is cumulative engine running time for this PID
divided by elapsed time, summed across engines. It can include overlapping work.
Tree time covers CPU construction of the GPUI element tree. Intervals include time
waiting for a redraw. Both are median / nearest-rank p95 in milliseconds.

| Dock | Seconds | CPU | Target | Working set | Private | GPU | Redraws | Tree | Interval |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Visible | 299.99 | 0.064% | Pass | 76.0 | 71.9 | 0.013% | 421 | 0.118 / 0.190 | 983.403 / 1017.346 |
| Hidden | 300.01 | 0.066% | Pass | 46.3 | 77.4 | 0.021% | 539 | 0.030 / 0.054 | 966.376 / 1017.501 |

The hidden run fixes the actual dock in its tucked state after two seconds to exclude
pointer wakeups. This measures steady-state cost only.

## 120 Hz scheduling trace

After three seconds, each phase requests 480 slots over four seconds. Draw includes
the interaction update and a forced GPUI draw on the UI thread. Interval measures
the time between draw starts. Both are median / p95 milliseconds. A miss is a skipped
slot or a draw finishing past its absolute deadline, (slot + 1) × 1000 / 120 ms.
The 8.33 ms budget includes dispatch delay. These are CPU-side timestamps on a
60 Hz desktop. Physical presentation at 120 Hz remains unverified.

| Interaction | Draw | Interval | Drawn | Skipped | Late | Total misses / 480 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dock magnification | 0.919 / 1.410 | 8.326 / 9.143 | 480 | 0 | 1 | 1 |
| Island expansion | 2.811 / 4.247 | 8.319 / 9.645 | 479 | 1 | 13 | 14 |
| Island pages | 1.597 / 2.678 | 8.305 / 10.236 | 480 | 0 | 3 | 3 |

## Replaying this sample

Run `python scripts/report.py --recorded` to recompute the tables from the
[recorded timings](benchmarks). The motion CSV stores the phase, requested slot,
relative start and draw duration in nanoseconds. The idle files contain counters
and compressed render timestamps. No screenshots, window titles, file paths or
notification contents are part of these samples. The measurements precede the
final visual refinements and GPUI tick deferral fix. Repeat the run before comparing future changes.

