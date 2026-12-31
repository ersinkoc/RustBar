# Frame wake and scheduling evidence

All native runs last 12 seconds on a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. Both screens were verified at 60 Hz after testing. The late threshold remains 12.5 ms. Band counts use the [previously identified](SCHEDULER.md) 100–120 ms range in a 593.75 ms period on this boot. The performance counter runs at 10 MHz.

## Where the old stall occurred

The [earlier report](HANDOFF.md) measured 292.99 ms at callback 546. The previous draw returned at +1.202 ms, wake occurred at +7.882 ms and posting began at +7.891 ms. The UI retrieved the message at +292.843 ms. That trace has no return timestamp for the post and no simultaneous kernel trace. It cannot separate a blocked call from descheduling. No second wake was recorded before retrieval.

## Concurrent Windows trace

An instrumented build using the original message queue recorded timestamps before and after PostMessageW. A simultaneous Windows Performance Recorder trace captured context switches and ready events. The trace reported zero lost events. Only events for the UI and clock threads were retained here, with their identifiers replaced by role numbers. No raw ETL or unrelated process names are included. The [CSwitch](https://learn.microsoft.com/en-us/windows/win32/etw/cswitch) and [ReadyThread](https://learn.microsoft.com/en-us/windows/win32/etw/readythread) timestamps are compared on the same counter.

Each row covers one late interval. Wake is measured from the preceding callback. Post span includes time spent off CPU while inside the post. Ready waits show the longest ready-to-run pair completely inside the interval. These times overlap. A dash means no complete pair was seen. All durations are in milliseconds.

| ID | Interval | To first wake | Post span | UI ready wait | Clock ready wait |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 17 | 13.983 | 13.857 | 0.039 | 0.010 | 1.459 |
| 231 | 15.217 | 13.455 | 1.510 | 1.475 | 0.576 |
| 302 | 19.216 | 8.176 | 3.551 | 0.033 | 0.011 |
| 444 | 15.286 | 10.841 | 4.029 | 0.031 | 0.744 |
| 586 | 16.105 | 9.007 | 6.932 | 6.884 | 0.010 |
| 728 | 14.604 | 9.013 | 0.090 | 3.595 | 0.030 |
| 799 | 18.053 | 14.908 | 0.363 | 0.012 | 0.014 |
| 869 | 16.735 | 16.311 | 0.034 | 0.012 | 4.098 |
| 1011 | 13.285 | 10.434 | 0.530 | 1.973 | 0.021 |
| 1082 | 14.898 | 9.383 | 0.100 | 2.133 | 1.022 |
| 1153 | 14.847 | 14.766 | 0.022 | 0.009 | 6.037 |
| 1367 | 15.802 | 12.556 | 2.398 | 0.021 | 0.017 |

Several mechanisms are visible. At ID 586 the UI was ready but did not run for about 6.88 ms. At ID 1153 the clock thread waited about 6.04 ms after becoming ready. Neither observation establishes what happened in the untraced 292.99 ms interval.

## Direct wake trial and final comparison

The trial compares the instrumented queued path with an auto-reset event. The UI offers the event only while waiting for one window. The clock thread can signal the UI without posting to its message queue. If unclaimed at the following tick, the final implementation routes the pending request back to the queue. Multiple windows and nested loops retain message delivery. No thread priorities or CPU masks are changed by the new path.

The trial recorded a 99.09 ms interval with ten merged ticks. Final and Reverse compare the event path with the old release. The candidate recorded 33 long intervals versus 31 and remains optional. Ship compares the standard shipping path against 0.3.20, followed by two explicit --event-clock checks using the same binary. The candidate comparison uses the 0.3.20 visual binary and the new build including fallback. CPU readings bracket each run. Event and fallback counts are restricted to the timed window, excluding warm-up. Marked runs use Desktop Duplication separately. The table counts late callbacks and missing output IDs independently.

| Series | Path | Mode | CPU % | Calls | p95 ms | Peak ms | Late | In band | Events | Fallbacks | Unseen |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Trial | Queue | native | 74/76 | 1436 | 8.90 | 20.22 | 12 | 10 | 0 | 0 | — |
| Trial | Event | native | 60/57 | 1437 | 8.76 | 20.77 | 9 | 8 | 1430 | 0 | — |
| Trial | Event | native | 58/73 | 1429 | 8.89 | 99.09 | 9 | 6 | 1422 | 0 | — |
| Trial | Queue | native | 77/43 | 1437 | 8.97 | 20.24 | 12 | 11 | 0 | 0 | — |
| Trial | Event | marked | 65/91 | 1440 | 8.87 | 15.48 | 6 | 6 | 1428 | 0 | 9 |
| Trial | Queue | marked | 100/76 | 1437 | 9.19 | 20.16 | 9 | 8 | 0 | 0 | 9 |
| Final | 0.3.20 | native | 60/77 | 1436 | 8.93 | 18.90 | 7 | 7 | 0 | 0 | — |
| Final | 0.3.21 | native | 84/79 | 1438 | 8.83 | 19.61 | 11 | 10 | 1426 | 2 | — |
| Final | 0.3.21 | native | 57/73 | 1439 | 8.82 | 18.70 | 7 | 7 | 1434 | 0 | — |
| Final | 0.3.20 | native | 51/68 | 1439 | 8.80 | 16.97 | 6 | 6 | 0 | 0 | — |
| Final | 0.3.21 | marked | 44/74 | 1438 | 8.98 | 18.04 | 11 | 8 | 1426 | 2 | 8 |
| Final | 0.3.20 | marked | 77/60 | 1438 | 9.31 | 19.72 | 15 | 10 | 0 | 0 | 8 |
| Reverse | 0.3.21 | native | 74/56 | 1438 | 8.85 | 23.22 | 11 | 8 | 1425 | 2 | — |
| Reverse | 0.3.20 | native | 55/77 | 1439 | 8.80 | 17.44 | 4 | 4 | 0 | 0 | — |
| Reverse | 0.3.20 | native | 70/52 | 1437 | 9.00 | 20.22 | 14 | 11 | 0 | 0 | — |
| Reverse | 0.3.21 | native | 67/59 | 1440 | 8.70 | 14.79 | 4 | 4 | 1436 | 0 | — |
| Reverse | 0.3.20 | marked | 51/65 | 1439 | 8.86 | 16.90 | 4 | 4 | 0 | 0 | 7 |
| Reverse | 0.3.21 | marked | 57/54 | 1437 | 8.81 | 18.80 | 8 | 8 | 1431 | 1 | 8 |
| Ship | 0.3.20 | native | 68/71 | 1439 | 9.00 | 20.90 | 8 | 7 | 0 | 0 | — |
| Ship | 0.3.21 | native | 76/51 | 1434 | 9.17 | 26.25 | 19 | 15 | 0 | 0 | — |
| Ship | 0.3.21 | native | 76/68 | 1434 | 9.18 | 23.53 | 16 | 10 | 0 | 0 | — |
| Ship | 0.3.20 | native | 71/74 | 1435 | 9.29 | 21.36 | 13 | 6 | 0 | 0 | — |
| Ship | 0.3.21 | marked | 79/91 | 1431 | 9.20 | 22.15 | 18 | 12 | 0 | 0 | 11 |
| Ship | 0.3.20 | marked | 41/45 | 1435 | 9.26 | 17.59 | 19 | 12 | 0 | 0 | 12 |
| Ship | 0.3.21 event | native | 48/62 | 1439 | 8.77 | 20.32 | 8 | 7 | 1431 | 1 | — |
| Ship | 0.3.21 event | marked | 57/62 | 1440 | 8.83 | 15.91 | 10 | 9 | 1427 | 0 | 10 |

## Paired event candidate results

Both orders use the same visual builds. CPU load was uncontrolled, and each set of four timing runs covers 48 seconds per build. The marked runs use a separate output reader. The absence of the earlier extreme interval in a small sample cannot establish that it has been eliminated.

| Version | Native calls | Late | In band | Peak ms | Marked IDs | Unseen |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.20 | 5751 | 31 | 28 | 20.22 | 2877 | 15 |
| 0.3.21 | 5755 | 33 | 29 | 23.22 | 2875 | 16 |

## Release defaults

These are the two default timing passes per release, excluding marked and experimental passes. Background load varies. Seeing a lower peak in a short comparison cannot establish that the 292.99 ms stall is fixed.

- 0.3.20 recorded 21 late intervals in 2874 calls. Peak 21.36 ms. Separate marked pass missed 12 of 1435 IDs.
- 0.3.21 recorded 35 late intervals in 2868 calls. Peak 26.25 ms. Separate marked pass missed 11 of 1431 IDs.

## All 40 unobserved markers from 0.3.20

Each ID reached the paint probe. Paint delay starts at the callback. Next paint measures the time until the next ID was painted. Output gap spans the last observed earlier ID and first observed later ID. The accumulated count belongs to that later sample. An accumulated count above one can indicate merged desktop updates. No reader sample proves physical scanout.

| Run | ID | Phase ms | Paint delay ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| confirm320 | 101 | 105.308 | 0.722 | 4.612 | 11.997 | 1 |
| confirm320 | 315 | 101.236 | 0.792 | 8.522 | 6.546 | 1 |
| confirm320 | 317 | 117.445 | 0.654 | 8.762 | 26.651 | 3 |
| confirm320 | 318 | 126.068 | 0.793 | 8.113 | 26.651 | 3 |
| confirm320 | 340 | 309.369 | 0.723 | 8.201 | 7.310 | 1 |
| confirm320 | 386 | 106.216 | 1.855 | 1.320 | 15.034 | 1 |
| confirm320 | 456 | 96.733 | 0.896 | 10.181 | 4.570 | 1 |
| confirm320 | 473 | 238.956 | 0.895 | 7.922 | 8.445 | 1 |
| confirm320 | 527 | 110.559 | 2.931 | 3.126 | 17.939 | 1 |
| confirm320 | 599 | 116.982 | 2.643 | 3.179 | 8.760 | 1 |
| confirm320 | 601 | 126.599 | 1.924 | 8.253 | 6.498 | 1 |
| confirm320 | 606 | 167.858 | 2.573 | 8.160 | 9.812 | 1 |
| confirm320 | 610 | 200.994 | 4.160 | 7.250 | 7.966 | 1 |
| confirm320 | 614 | 234.566 | 3.997 | 7.183 | 8.818 | 1 |
| confirm320 | 669 | 98.829 | 1.086 | 12.142 | 5.754 | 1 |
| confirm320 | 698 | 341.812 | 1.435 | 6.805 | 12.198 | 1 |
| confirm320 | 701 | 365.442 | 1.843 | 8.884 | 6.277 | 1 |
| confirm320 | 740 | 97.053 | 6.725 | 5.427 | 4.712 | 1 |
| confirm320 | 812 | 107.935 | 2.745 | 2.988 | 18.512 | 1 |
| confirm320 | 883 | 107.087 | 5.963 | 2.959 | 11.255 | 1 |
| confirm320 | 954 | 115.381 | 2.045 | 2.703 | 7.052 | 1 |
| confirm320 | 1059 | 388.620 | 1.281 | 8.858 | 12.680 | 1 |
| confirm320 | 1061 | 405.135 | 1.158 | 8.333 | 5.971 | 1 |
| confirm320 | 1095 | 94.732 | 0.859 | 9.351 | 17.467 | 1 |
| confirm320 | 1380 | 111.488 | 3.089 | 1.840 | 10.418 | 1 |
| repeat320 | 381 | 95.336 | 0.405 | 8.394 | 8.883 | 1 |
| repeat320 | 481 | 334.980 | 8.681 | 5.939 | 9.399 | 1 |
| repeat320 | 721 | 553.922 | 6.188 | 6.309 | 11.619 | 1 |
| repeat320 | 723 | 570.500 | 2.795 | 8.906 | 8.922 | 1 |
| repeat320 | 727 | 9.978 | 2.358 | 8.290 | 6.244 | 1 |
| repeat320 | 738 | 109.402 | 4.152 | 2.159 | 14.287 | 1 |
| repeat320 | 809 | 107.472 | 1.744 | 2.423 | 3.680 | 1 |
| repeat320 | 881 | 111.252 | 3.031 | 3.988 | 8.738 | 1 |
| repeat320 | 927 | 492.214 | 1.929 | 5.333 | 3.667 | 1 |
| repeat320 | 1023 | 109.828 | 2.834 | 1.689 | 5.657 | 1 |
| repeat320 | 1080 | 577.532 | 4.042 | 4.773 | 9.873 | 1 |
| repeat320 | 1165 | 97.881 | 11.321 | 1.873 | 10.679 | 1 |
| repeat320 | 1200 | 389.461 | 5.841 | 3.978 | 14.344 | 1 |
| repeat320 | 1341 | 376.981 | 2.897 | 7.192 | 8.523 | 1 |
| repeat320 | 1363 | 561.813 | 7.289 | 6.199 | 11.267 | 1 |

Of 40 IDs, 14 landed in the scheduler band, 13 were followed by another paint in less than half a refresh interval and 2 had a successor with multiple accumulated desktop updates. These categories overlap. The original stall and output misses came from separate runs. Replay with `python -X utf8 scripts/wake-report.py` from the repository root.
