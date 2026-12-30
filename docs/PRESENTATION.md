# Windows presentation trace · 0.3.8

The same 12-second sequence ran on the secondary 3840 × 2160 display at 120 Hz.
The median of 120 vertical blank waits was 8.333 ms. Both displays
were back at 60 Hz after capture. The [previous run](NATIVE.md) had 17 intervals
over 12.5 ms. This instrumented run had **11**.
The probes differ and both runs are short.

| Metric | Measurement |
| --- | ---: |
| GPUI callbacks | 1436 (119.67/s) |
| Median interval | 8.337 ms |
| p95 interval | 10.242 ms |
| Longest interval | 21.515 ms |
| Successful DXGI Present calls | 1436 |
| Unavailable statistics samples | 1 |
| Distinct in-window PresentCount values observed | 704 |

| Four-second window | Callbacks | Present calls | Distinct reported IDs within window |
| --- | ---: | ---: | ---: |
| Dock | 478 | 478 | 238 |
| Island expansion | 479 | 479 | 232 |
| Island pages | 479 | 479 | 233 |

The diagnostic build samples [DXGI frame statistics](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_frame_statistics)
after each Present on RustBar's own swap chain. A 10 MHz performance counter
aligns callbacks with submissions. PresentCount may repeat or jump. A sample
can refer to an earlier submission. The table excludes invalid samples and
IDs from before each window. Observed IDs are a lower bound. This trace
does not establish 120 unique displayed frames per second or a drop count.

Run `python scripts/build-dxgi.py` from the source checkout. With a secondary
display already at 120 Hz, run `./scripts/check-refresh.ps1 -Binary target/rustbar-dxgi.exe`.
The probe uses a temporary renderer copy under target. The shipping build
uses the original locked dependency. Replay the [data](benchmarks/presentation-0.3.8)
with `python scripts/presentation-report.py`.

## Forced draws

Three isolated runs each requested 480 slots per scene at 120 Hz on a 60 Hz desktop.
The [0.3.7 baseline](PACING.md) missed 25 of 4,320 deadlines in an earlier session.
The new runs buffer trace output and adjust worker scheduling, so this is not
a controlled estimate of the shipping change alone.

| Scene | Skipped | Late draws | Total misses |
| --- | ---: | ---: | ---: |
| Dock | 0 | 3 | 3 |
| Island expansion | 0 | 10 | 10 |
| Island pages | 0 | 3 | 3 |

Total missed deadlines were **16 of 4,320**. Reproduce with `./scripts/measure-presentation.ps1`.

The [first 0.3.8 trial](benchmarks/presentation-0.3.8/initial.json.gz) missed 35 deadlines.
The final benchmark arms the next timer before drawing and drains any stale
wake after an overrun. This changes only the forced workload. Native playback
continues to use GPUI callbacks. The native diagnostic build predates the
benchmark change and the final dashboard layout checks.
