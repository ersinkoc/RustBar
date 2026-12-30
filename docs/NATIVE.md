# Activity Island on a 4K 120 Hz display

Two 0.3.7 visual builds ran on the same secondary display. Both used the
same six app pins, a three-second warm-up, no forced draws and no benchmark
timer. Each run covered four seconds of dock magnification, four seconds of
Island expansion and four seconds of page changes. The test clock follows
GPUI's next-frame callbacks. The renderer does not take input focus.

Windows reported 3840 × 2160 at 120 Hz during each test. A separate sample
of 120 vertical blank waits checked the adapter output. Windows returned
to the original 3840 × 2160 at 60 Hz after each run.

| Window policy | VBlank median | Callbacks in 12 s | Callbacks/s | Median interval | p95 interval | Gaps over 12.5 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Default inactive cap | 8.329 ms | 357 | 29.75 | 33.477 ms | 40.352 ms | 356 |
| Compositor pacing | 8.333 ms | 1431 | 119.25 | 8.320 ms | 10.621 ms | 17 |

| Scene | Window policy | Callbacks | Callbacks/s | Median ms | p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| Dock magnification | Default inactive cap | 120 | 30.00 | 33.377 | 41.408 |
| Island expansion | Default inactive cap | 119 | 29.75 | 33.556 | 40.277 |
| Island pages | Default inactive cap | 118 | 29.50 | 33.570 | 38.860 |
| Dock magnification | Compositor pacing | 479 | 119.75 | 8.341 | 10.683 |
| Island expansion | Compositor pacing | 477 | 119.25 | 8.258 | 10.551 |
| Island pages | Compositor pacing | 475 | 118.75 | 8.345 | 10.569 |

The threshold is 1.5 refresh periods. An interval over it is a delayed
callback, not a count of lost presentations. Neither the callback probe
nor vertical blank waits can establish that every GPU frame was presented.

The default window capped inactive callbacks at 33,333 µs. RustBar now
keeps the dock unfocused and follows compositor frame requests. Power and
thermal limits remain in place. The noninteractive [forced workload](PACING.md)
measures a different path.

Run `python scripts/native-report.py` to replay the [recorded samples](benchmarks/native-0.3.7).
The callback CSV files contain phase and nanoseconds since the first callback.
The JSON files contain consecutive vertical blank intervals in milliseconds.

