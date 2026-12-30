# Dock magnification · 0.3.5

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
| Dock magnification | 0.3.4 | 0.799 | 1.157 | 0 | 2 | 2 |
| Dock magnification | 0.3.5 | 0.722 | 1.060 | 0 | 5 | 5 |
| Island expansion | 0.3.4 | 1.517 | 2.139 | 0 | 2 | 2 |
| Island expansion | 0.3.5 | 1.436 | 2.059 | 0 | 9 | 9 |
| Island page changes | 0.3.4 | 1.284 | 1.784 | 0 | 3 | 3 |
| Island page changes | 0.3.5 | 1.257 | 1.857 | 0 | 6 | 6 |

## Reproduction

Run `python scripts/island-report.py --dock` to replay the [recorded timings](benchmarks/dock-0.3.5/traces.json.gz).
For a new measurement, supply separate locked visual-tests builds to
`./scripts/compare-island.ps1 -Pinned -Before <0.3.4.exe> -After <0.3.5.exe>`.
This replaces the recorded archive. Both builds use the same alternating order
and six pins. The earlier Island report used a different desktop workload.

