# UI queue and output at 120 Hz

A native run measures callbacks for four seconds of dock motion, four of Island expansion and four of page transitions. A separate marked run adds a Desktop Duplication reader. Both use a 3840 × 2160 secondary display at 120 Hz with the primary at 60 Hz. CPU samples bracket each run. Sequential runs do not control background load.

| Build | Mode | CPU % | Calls | Median ms | p95 ms | Peak ms | Over 12.5 ms | Unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.14 archive | native | 71/22 | 1440 | 8.33 | 8.87 | 16.32 | 2 | — |
| 0.3.14 archive | marked | 20/26 | 1438 | 8.34 | 8.68 | 16.85 | 6 | 1 |
| 0.3.14 run 1 | native | 74/29 | 1439 | 8.33 | 8.70 | 16.37 | 2 | — |
| 0.3.14 run 1 | marked | 40/42 | 1440 | 8.33 | 8.78 | 14.28 | 4 | 2 |
| 0.3.15 run 2 | native | 15/26 | 1440 | 8.33 | 8.59 | 12.94 | 2 | — |
| 0.3.15 run 2 | marked | 31/40 | 1439 | 8.33 | 8.91 | 17.55 | 5 | 6 |
| 0.3.15 run 3 | native | 40/14 | 1439 | 8.33 | 8.78 | 17.95 | 7 | — |
| 0.3.15 run 3 | marked | 36/13 | 1440 | 8.33 | 8.57 | 17.13 | 3 | 2 |
| 0.3.15 run 4 | native | 55/10 | 1440 | 8.33 | 8.69 | 15.33 | 4 | — |
| 0.3.15 run 4 | marked | 28/27 | 1440 | 8.33 | 8.70 | 13.67 | 2 | 1 |

## Late callbacks and the archived 509 marker

The time from posting to dispatch includes Windows scheduling and queued UI work. An em dash indicates missing or unordered timestamps. The input column measures Direct Manipulation update and pending input handling.

| Build | Mode | ID | Interval ms | Post to dispatch ms | Dispatch to request ms | Input ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0.3.14 archive | native | 188 | 16.32 | 7.65 | 0.38 | — |
| 0.3.14 archive | native | 1328 | 12.92 | 3.44 | 0.04 | — |
| 0.3.14 archive | marked | 82 | 13.72 | 3.24 | 0.22 | — |
| 0.3.14 archive | marked | 153 | 13.23 | 4.88 | 0.06 | — |
| 0.3.14 archive | marked | 509 | 14.03 | 4.92 | 0.06 | — |
| 0.3.14 archive | marked | 866 | 13.55 | 3.92 | 0.10 | — |
| 0.3.14 archive | marked | 1222 | 16.85 | 6.31 | 0.37 | — |
| 0.3.14 archive | marked | 1437 | 16.21 | 0.10 | 0.06 | — |
| 0.3.14 run 1 | native | 277 | 16.28 | 4.92 | 0.43 | — |
| 0.3.14 run 1 | native | 1417 | 16.37 | 6.81 | 0.11 | — |
| 0.3.14 run 1 | marked | 483 | 13.29 | 4.07 | 0.01 | — |
| 0.3.14 run 1 | marked | 768 | 12.76 | 0.06 | 0.04 | — |
| 0.3.14 run 1 | marked | 840 | 14.28 | 4.81 | 0.03 | — |
| 0.3.14 run 1 | marked | 982 | 12.89 | 0.07 | 0.04 | — |
| 0.3.15 run 2 | native | 35 | 12.94 | 2.03 | 0.18 | 0.00 |
| 0.3.15 run 2 | native | 1246 | 12.61 | 0.05 | 0.03 | 0.00 |
| 0.3.15 run 2 | marked | 216 | 13.59 | 2.83 | 0.08 | 0.00 |
| 0.3.15 run 2 | marked | 359 | 17.55 | 7.02 | 0.41 | 0.00 |
| 0.3.15 run 2 | marked | 572 | 14.20 | 4.05 | 0.24 | 0.00 |
| 0.3.15 run 2 | marked | 643 | 14.33 | 5.16 | 0.10 | 0.00 |
| 0.3.15 run 2 | marked | 1213 | 13.91 | 1.79 | 0.40 | 0.01 |
| 0.3.15 run 3 | native | 29 | 12.52 | 0.04 | 0.04 | 0.00 |
| 0.3.15 run 3 | native | 170 | 15.57 | 0.14 | 0.02 | 0.00 |
| 0.3.15 run 3 | native | 313 | 14.73 | 3.71 | 0.08 | 0.00 |
| 0.3.15 run 3 | native | 1025 | 17.95 | 9.33 | 0.34 | 0.00 |
| 0.3.15 run 3 | native | 1096 | 14.67 | 6.06 | 0.08 | 0.00 |
| 0.3.15 run 3 | native | 1168 | 13.83 | 6.39 | 0.15 | 0.00 |
| 0.3.15 run 3 | native | 1238 | 14.61 | 2.81 | 2.01 | 0.00 |
| 0.3.15 run 3 | marked | 525 | 16.89 | — | 7.61 | 0.00 |
| 0.3.15 run 3 | marked | 1024 | 14.00 | 5.59 | 0.15 | 0.00 |
| 0.3.15 run 3 | marked | 1095 | 17.13 | 5.99 | 2.89 | 0.00 |
| 0.3.15 run 4 | native | 184 | 13.39 | 0.09 | 0.03 | 0.00 |
| 0.3.15 run 4 | native | 540 | 15.33 | 5.48 | 0.07 | 0.00 |
| 0.3.15 run 4 | native | 896 | 13.85 | 4.57 | 0.06 | 0.00 |
| 0.3.15 run 4 | native | 968 | 13.49 | 2.94 | 0.06 | 0.00 |
| 0.3.15 run 4 | marked | 298 | 13.67 | 0.04 | 0.02 | 0.00 |
| 0.3.15 run 4 | marked | 940 | 13.02 | 0.04 | 3.85 | 0.00 |

## Marker review

| Build | ID | Call to paint ms | Next paint ms | Adjacent IDs | Reader gap ms |
| --- | ---: | ---: | ---: | --- | ---: |
| 0.3.14 archive | 509 | 2.03 | 3.02 | 508 / 510 | 11.96 |
| 0.3.14 run 1 | 483 | 3.27 | 5.57 | 482 / 484 | 7.44 |
| 0.3.14 run 1 | 768 | 1.84 | 2.97 | 767 / 769 | 2.99 |
| 0.3.15 run 2 | 480 | 7.25 | 4.88 | 479 / 481 | 6.94 |
| 0.3.15 run 2 | 500 | 6.13 | 2.93 | 499 / 501 | 5.00 |
| 0.3.15 run 2 | 571 | 0.83 | 14.87 | 570 / 572 | 14.36 |
| 0.3.15 run 2 | 643 | 2.00 | 2.24 | 642 / 644 | 7.39 |
| 0.3.15 run 2 | 749 | 3.80 | 8.30 | 748 / 750 | 7.91 |
| 0.3.15 run 2 | 856 | 6.82 | 3.02 | 855 / 857 | 5.44 |
| 0.3.15 run 3 | 525 | 1.35 | 3.88 | 524 / 526 | 14.20 |
| 0.3.15 run 3 | 1095 | 1.18 | 1.00 | 1094 / 1096 | 8.81 |
| 0.3.15 run 4 | 298 | 0.55 | 3.23 | 297 / 299 | 13.70 |

## Foreground batches

An overlap means some part of a foreground batch ran between successive callbacks. It does not by itself establish the cause of the delay.

| Build | Mode | Batches | Ticks promoted | Long intervals with overlap |
| --- | --- | ---: | ---: | ---: |
| 0.3.15 run 2 | native | 129 | 1 | 1 |
| 0.3.15 run 2 | marked | 130 | 1 | 0 |
| 0.3.15 run 3 | native | 131 | 3 | 2 |
| 0.3.15 run 3 | marked | 130 | 3 | 0 |
| 0.3.15 run 4 | native | 128 | 2 | 0 |
| 0.3.15 run 4 | marked | 129 | 4 | 1 |

## Recurrence check

The early captures suggested a spacing of about 71.25 refresh intervals. Each row compares consecutive long intervals with the nearest positive multiple of 593.75 ms. Runs with fewer than two long intervals have no distances. The 12.5 ms tolerance and candidate period are exploratory and do not establish a driver or hardware cause.

| Build | Mode | Distances | Within tolerance | Median error ms |
| --- | --- | ---: | ---: | ---: |
| 0.3.14 archive | native | 1 | 1 | 3.01 |
| 0.3.14 archive | marked | 5 | 4 | 2.51 |
| 0.3.14 run 1 | native | 1 | 1 | 0.50 |
| 0.3.14 run 1 | marked | 3 | 3 | 5.55 |
| 0.3.15 run 2 | native | 1 | 1 | 2.15 |
| 0.3.15 run 2 | marked | 4 | 4 | 1.55 |
| 0.3.15 run 3 | native | 6 | 6 | 4.72 |
| 0.3.15 run 3 | marked | 2 | 2 | 0.84 |
| 0.3.15 run 4 | native | 3 | 3 | 3.25 |
| 0.3.15 run 4 | marked | 1 | 1 | 5.80 |

## Independent Windows timer

With RustBar closed and both displays back at 60 Hz, a separate PowerShell process armed a one-shot high-resolution timer for 2 ms after each completion for 12 seconds. The measurement includes scheduling and loop overhead. It recorded 5,359 timestamps. The longest interval was 11.46 ms.

In the eight same-session application runs, all 29 long intervals ended between 105.27 and 118.87 ms modulo 593.75 ms on the performance counter. In the independent control, 14 of 15 intervals above 5 ms ended in the 100–120 ms band. The control demonstrates a similar timing pattern without RustBar. It does not identify a cause or justify excluding any long intervals.

The period and band are exploratory and tied to this recording session. Different boot sessions cannot be compared by absolute counter phase. Run the independent probe with `./scripts/test-clock-floor.ps1`. Its default output goes to the local target directory.


The archived clock posted on time for 188, followed by 7.65 ms before dispatch. Callback 1328 combined a later wake with 3.44 ms of dispatch delay. In the independent marked run, 509 waited 4.92 ms before dispatch and reached paint. A successor followed 3.02 ms later. The reader observed 508 and 510 with no sample of 509 in between. The trace cannot distinguish a superseded frame from an unobserved one.

Version 0.3.15 checks for one pending clock tick before executing a foreground task batch and yields between runnables at 500 microseconds. The budget cannot interrupt an individual runnable. Run 1 repeats the 0.3.14 control. Run 2 introduces queue scheduling. Run 3 also requests unthrottled execution during motion. Run 4 removes that request and checks the pending flag before probing the queue. All recorded Island transitions used clipping. Physical display scanout remains unmeasured.

Replay with `python scripts/queue-report.py` from the repository root.
