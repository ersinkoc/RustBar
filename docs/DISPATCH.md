# Frame delivery and queue timing

The comparison uses a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. Each run covers four seconds each of dock motion, expansion and page changes. Native runs measure callbacks. Marked runs add a Desktop Duplication reader and sequence numbers. CPU values are endpoint samples for the whole machine.

| Build | Mode | CPU % start/end | Calls | p95 ms | Peak ms | Over 12.5 ms | Unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0.3.13 archive | native | 90/91 | 1439 | 8.91 | 18.25 | 7 | — |
| 0.3.13 archive | marked | 82/80 | 1438 | 8.91 | 23.15 | 10 | 8 |
| 0.3.13 repeat | native | 79/23 | 1439 | 8.80 | 17.54 | 6 | — |
| 0.3.13 repeat | marked | 45/43 | 1439 | 8.69 | 21.12 | 4 | 4 |
| 0.3.14 initial | native | 17/44 | 1438 | 8.75 | 18.28 | 5 | — |
| 0.3.14 initial | marked | 49/32 | 1440 | 8.76 | 15.96 | 5 | 8 |
| 0.3.14 priority | native | 37/24 | 1440 | 8.75 | 16.13 | 2 | — |
| 0.3.14 priority | marked | 19/34 | 1439 | 8.82 | 19.56 | 4 | 8 |
| 0.3.14 surface | native | 71/22 | 1440 | 8.87 | 16.32 | 2 | — |
| 0.3.14 surface | marked | 20/26 | 1438 | 8.68 | 16.85 | 6 | 1 |

## Late callbacks

Times are in milliseconds. Each row uses the last matching event within that interval. A dash means no ordered pair was recorded.

| Build | ID | Gap | Previous callback to wake | Wake to post | Post to dispatch |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.3.13 archive | 42 | 15.72 | 15.54 | 0.01 | — |
| 0.3.13 archive | 301 | 15.07 | 14.29 | 0.01 | 0.73 |
| 0.3.13 archive | 482 | 15.13 | 8.28 | 0.01 | 6.82 |
| 0.3.13 archive | 800 | 14.87 | 11.95 | 0.01 | 2.78 |
| 0.3.13 archive | 1014 | 12.62 | 12.52 | 0.01 | 0.05 |
| 0.3.13 archive | 1258 | 18.25 | 16.59 | — | 9.89 |
| 0.3.13 archive | 1369 | 15.12 | 12.87 | 0.02 | 2.06 |
| 0.3.13 repeat | 282 | 16.03 | 7.75 | 0.01 | 5.36 |
| 0.3.13 repeat | 425 | 14.64 | 8.23 | 0.01 | 6.24 |
| 0.3.13 repeat | 639 | 14.58 | 14.18 | 0.01 | 0.33 |
| 0.3.13 repeat | 853 | 12.58 | 8.76 | 0.01 | 3.25 |
| 0.3.13 repeat | 1351 | 17.54 | 15.40 | 0.01 | 2.04 |
| 0.3.13 repeat | 1422 | 14.94 | 8.33 | 0.01 | 0.04 |
| 0.3.14 initial | 449 | 14.59 | 9.74 | 0.01 | 4.78 |
| 0.3.14 initial | 482 | 13.88 | 8.28 | 0.01 | 5.54 |
| 0.3.14 initial | 520 | 12.91 | 12.62 | 0.02 | 0.22 |
| 0.3.14 initial | 591 | 17.31 | 12.38 | 0.01 | 4.59 |
| 0.3.14 initial | 1374 | 18.28 | 8.26 | 0.01 | 9.91 |
| 0.3.14 priority | 47 | 16.13 | 8.23 | 0.00 | 4.46 |
| 0.3.14 priority | 482 | 14.35 | 8.32 | 0.00 | 6.01 |
| 0.3.14 surface | 188 | 16.32 | 8.27 | 0.01 | 7.65 |
| 0.3.14 surface | 1328 | 12.92 | 9.41 | 0.01 | 3.44 |

## Unseen markers

| Build | ID | Call to paint ms | Next paint ms | Adjacent IDs | Reader interval ms |
| --- | ---: | ---: | ---: | --- | ---: |
| 0.3.13 archive | 283 | 1.20 | 1.04 | 282 / 284 | 9.68 |
| 0.3.13 archive | 481 | 6.92 | 11.59 | 480 / 482 | 28.02 |
| 0.3.13 archive | 483 | 1.96 | 4.20 | 482 / 484 | 7.60 |
| 0.3.13 archive | 639 | 1.28 | 10.42 | 638 / 640 | 7.57 |
| 0.3.13 archive | 782 | 1.59 | 3.12 | 781 / 783 | 3.49 |
| 0.3.13 archive | 1067 | 1.29 | 3.00 | 1066 / 1068 | 13.13 |
| 0.3.13 archive | 1138 | 1.45 | 6.11 | 1137 / 1139 | 4.67 |
| 0.3.13 archive | 1374 | 1.56 | 1.85 | 1373 / 1375 | 10.32 |
| 0.3.13 repeat | 410 | 0.83 | 4.04 | 409 / 411 | 11.33 |
| 0.3.13 repeat | 481 | 9.38 | 14.47 | 480 / 483 | 29.30 |
| 0.3.13 repeat | 482 | 2.74 | 3.76 | 480 / 483 | 29.30 |
| 0.3.13 repeat | 694 | 1.42 | 1.34 | 693 / 695 | 13.99 |
| 0.3.14 initial | 29 | 0.65 | 8.41 | 28 / 30 | 16.20 |
| 0.3.14 initial | 63 | 0.84 | 6.96 | 62 / 64 | 2.94 |
| 0.3.14 initial | 200 | 0.68 | 8.14 | 199 / 201 | 17.48 |
| 0.3.14 initial | 209 | 0.76 | 8.25 | 208 / 210 | 16.60 |
| 0.3.14 initial | 419 | 0.81 | 2.96 | 418 / 420 | 6.17 |
| 0.3.14 initial | 452 | 0.52 | 7.89 | 451 / 453 | 17.14 |
| 0.3.14 initial | 481 | 5.59 | 8.94 | 480 / 482 | 19.58 |
| 0.3.14 initial | 633 | 2.16 | 1.99 | 632 / 634 | 8.64 |
| 0.3.14 priority | 172 | 0.59 | 9.54 | 171 / 173 | 11.90 |
| 0.3.14 priority | 180 | 0.81 | 8.20 | 179 / 181 | 2.09 |
| 0.3.14 priority | 244 | 4.15 | 0.78 | 243 / 245 | 10.09 |
| 0.3.14 priority | 366 | 0.75 | 8.58 | 365 / 367 | 8.62 |
| 0.3.14 priority | 386 | 0.72 | 5.25 | 385 / 387 | 4.45 |
| 0.3.14 priority | 392 | 0.79 | 8.36 | 391 / 393 | 6.44 |
| 0.3.14 priority | 481 | 6.60 | 10.88 | 480 / 483 | 27.64 |
| 0.3.14 priority | 482 | 3.04 | 3.46 | 480 / 483 | 27.64 |
| 0.3.14 surface | 509 | 2.03 | 3.02 | 508 / 510 | 11.96 |

All eight archived IDs reached paint. Five had a successor within 5 ms. ID 481 coincided with the first expansion and a 28 ms gap between adjacent observations. IDs 639 and 1138 also had adjacent output IDs with no matching sample. These records cannot distinguish a superseded frame from an unobserved one or establish physical scanout.

The final native run recorded two long intervals. Dispatch followed posting by 7.65 ms for ID 188 and 3.44 ms for ID 1328. In the separate marked run, 509 reached paint and its successor followed 3.02 ms later. Both runs show exactly eight region changes and zero window resizes during measurement. CPU load differed across runs, so these numbers do not establish a general zero-stall guarantee.

Version 0.3.14 selects Island size before requesting placement, checks DWM cloaking less often for visible windows and services a pending compositor message between short foreground batches. The priority build replaced the multimedia scheduling registration with a scoped thread priority change during motion. The surface build retains that change and reserves a clipped backing surface so opening the Island only changes the native region. The control and candidates ran sequentially under changing machine load. The comparison cannot isolate the effect of any single change.

Replay with `python scripts/dispatch-report.py` from the repository root.
