# 4K delivery at 120 Hz

Each 12-second run covers the dock, Island expansion and page changes. Native runs measure callbacks. Marked runs add a reader that can miss short-lived frames. Neither test measures light emitted by the display. Counts use a strict 12.5 ms threshold.

| Build | Run | Mode | Host CPU % before/after | Calls | p95 ms | Max ms | Long | Unseen IDs |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.12 | 4 | marked | 18/27 | 1443 | 8.55 | 13.25 | 1 | 5 |
| 0.3.12 | 4 | native | 43/24 | 1442 | 8.65 | 16.60 | 2 | — |
| 0.3.13 | 1 | native | 76/68 | 1439 | 8.85 | 21.07 | 6 | — |
| 0.3.13 | 1 | marked | 51/45 | 1439 | 8.72 | 17.89 | 4 | 6 |
| 0.3.13 | 2 | native | 100/96 | 1434 | 10.46 | 28.46 | 18 | — |
| 0.3.13 | 2 | marked | 93/85 | 1435 | 9.40 | 18.78 | 17 | 38 |
| 0.3.13 | 3 | native | 90/91 | 1439 | 8.91 | 18.25 | 7 | — |
| 0.3.13 | 3 | marked | 82/80 | 1438 | 8.91 | 23.15 | 10 | 8 |

## Late native callbacks and missing output markers

| Build | Run | Mode | ID | Time s | Prior interval ms | Post to dispatch ms | Call to paint ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.12 | 4 | marked | 481 | 4.000 | 8.26 | 0.12 | 5.13 |
| 0.3.12 | 4 | marked | 601 | 5.000 | 8.30 | 0.03 | 2.96 |
| 0.3.12 | 4 | marked | 604 | 5.017 | 8.37 | 0.04 | 7.72 |
| 0.3.12 | 4 | marked | 722 | 6.000 | 8.33 | 0.05 | 2.75 |
| 0.3.12 | 4 | marked | 843 | 7.000 | 8.28 | 0.04 | 2.80 |
| 0.3.12 | 4 | native | 109 | 0.908 | 16.60 | 6.88 | — |
| 0.3.12 | 4 | native | 481 | 4.013 | 13.11 | 4.83 | — |
| 0.3.13 | 1 | native | 482 | 4.015 | 14.99 | 6.76 | — |
| 0.3.13 | 1 | native | 706 | 5.881 | 14.40 | 5.18 | — |
| 0.3.13 | 1 | native | 848 | 7.064 | 13.87 | 3.50 | — |
| 0.3.13 | 1 | native | 1062 | 8.855 | 21.07 | 12.32 | — |
| 0.3.13 | 1 | native | 1275 | 10.630 | 12.59 | 4.21 | — |
| 0.3.13 | 1 | native | 1417 | 11.813 | 12.67 | 4.40 | — |
| 0.3.13 | 1 | marked | 305 | 2.535 | 9.94 | 0.05 | 0.57 |
| 0.3.13 | 1 | marked | 315 | 2.617 | 8.41 | 0.12 | 0.70 |
| 0.3.13 | 1 | marked | 481 | 4.000 | 8.10 | 0.06 | 4.66 |
| 0.3.13 | 1 | marked | 662 | 5.515 | 15.19 | 5.35 | 1.39 |
| 0.3.13 | 1 | marked | 875 | 7.287 | 11.41 | 1.53 | 1.36 |
| 0.3.13 | 1 | marked | 1018 | 8.482 | 15.28 | 3.41 | 1.40 |
| 0.3.13 | 2 | native | 34 | 0.276 | 13.49 | 4.92 | — |
| 0.3.13 | 2 | native | 89 | 0.750 | 28.46 | 0.29 | — |
| 0.3.13 | 2 | native | 183 | 1.536 | 14.75 | 0.06 | — |
| 0.3.13 | 2 | native | 317 | 2.658 | 20.42 | 0.46 | — |
| 0.3.13 | 2 | native | 388 | 3.251 | 13.65 | 0.10 | — |
| 0.3.13 | 2 | native | 480 | 4.025 | 19.96 | 12.33 | — |
| 0.3.13 | 2 | native | 529 | 4.435 | 14.67 | 0.08 | — |
| 0.3.13 | 2 | native | 533 | 4.468 | 13.65 | 0.06 | — |
| 0.3.13 | 2 | native | 600 | 5.028 | 15.18 | 3.68 | — |
| 0.3.13 | 2 | native | 785 | 6.569 | 13.60 | 6.51 | — |
| 0.3.13 | 2 | native | 885 | 7.403 | 15.54 | 0.67 | — |
| 0.3.13 | 2 | native | 903 | 7.556 | 16.44 | 8.46 | — |
| 0.3.13 | 2 | native | 1050 | 8.784 | 13.07 | 0.09 | — |
| 0.3.13 | 2 | native | 1076 | 9.003 | 15.12 | 0.05 | — |
| 0.3.13 | 2 | native | 1098 | 9.185 | 14.25 | 0.11 | — |
| 0.3.13 | 2 | native | 1240 | 10.374 | 19.23 | 10.45 | — |
| 0.3.13 | 2 | native | 1311 | 10.974 | 18.98 | 0.07 | — |
| 0.3.13 | 2 | native | 1324 | 11.085 | 12.82 | 0.07 | — |
| 0.3.13 | 2 | marked | 2 | 0.016 | 15.97 | 0.06 | 0.99 |
| 0.3.13 | 2 | marked | 37 | 0.300 | 8.40 | 0.07 | 1.07 |
| 0.3.13 | 2 | marked | 52 | 0.425 | 8.46 | 0.05 | 1.08 |
| 0.3.13 | 2 | marked | 150 | 1.247 | 13.49 | 0.09 | 1.21 |
| 0.3.13 | 2 | marked | 266 | 2.208 | 8.19 | 0.06 | 0.95 |
| 0.3.13 | 2 | marked | 278 | 2.310 | 9.57 | 1.46 | 1.05 |
| 0.3.13 | 2 | marked | 279 | 2.320 | 10.44 | 3.63 | 0.89 |
| 0.3.13 | 2 | marked | 316 | 2.625 | 8.30 | 0.06 | 0.82 |
| 0.3.13 | 2 | marked | 355 | 2.950 | 8.18 | 0.05 | 0.92 |
| 0.3.13 | 2 | marked | 477 | 3.967 | 8.33 | 0.04 | 0.75 |
| 0.3.13 | 2 | marked | 481 | 4.000 | 6.35 | 0.06 | 8.95 |
| 0.3.13 | 2 | marked | 482 | 4.019 | 18.57 | 10.27 | 4.48 |
| 0.3.13 | 2 | marked | 484 | 4.038 | 12.78 | 0.05 | 3.10 |
| 0.3.13 | 2 | marked | 485 | 4.043 | 4.46 | 1.34 | 2.54 |
| 0.3.13 | 2 | marked | 486 | 4.050 | 7.20 | 0.07 | 3.01 |
| 0.3.13 | 2 | marked | 487 | 4.059 | 8.39 | 0.06 | 2.80 |
| 0.3.13 | 2 | marked | 488 | 4.068 | 9.03 | 0.67 | 2.79 |
| 0.3.13 | 2 | marked | 489 | 4.075 | 7.63 | 0.06 | 2.87 |
| 0.3.13 | 2 | marked | 492 | 4.100 | 8.30 | 0.04 | 2.91 |
| 0.3.13 | 2 | marked | 550 | 4.593 | 18.20 | 9.65 | 1.88 |
| 0.3.13 | 2 | marked | 569 | 4.742 | 7.40 | 0.11 | 1.61 |
| 0.3.13 | 2 | marked | 570 | 4.750 | 8.21 | 0.06 | 1.62 |
| 0.3.13 | 2 | marked | 620 | 5.175 | 8.37 | 0.05 | 3.41 |
| 0.3.13 | 2 | marked | 837 | 7.000 | 8.33 | 0.05 | 4.57 |
| 0.3.13 | 2 | marked | 838 | 7.009 | 8.88 | 0.48 | 2.64 |
| 0.3.13 | 2 | marked | 954 | 7.975 | 7.51 | 0.05 | 1.52 |
| 0.3.13 | 2 | marked | 959 | 8.022 | 13.70 | 5.14 | 1.84 |
| 0.3.13 | 2 | marked | 990 | 8.275 | 8.19 | 0.07 | 1.61 |
| 0.3.13 | 2 | marked | 1046 | 8.746 | 12.75 | 0.08 | 1.56 |
| 0.3.13 | 2 | marked | 1117 | 9.334 | 8.30 | 0.03 | 1.20 |
| 0.3.13 | 2 | marked | 1191 | 9.956 | 12.50 | 0.05 | 1.54 |
| 0.3.13 | 2 | marked | 1197 | 10.002 | 8.87 | 0.12 | 4.37 |
| 0.3.13 | 2 | marked | 1199 | 10.017 | 5.97 | 0.06 | 1.32 |
| 0.3.13 | 2 | marked | 1205 | 10.067 | 8.11 | 0.07 | 1.68 |
| 0.3.13 | 2 | marked | 1207 | 10.084 | 8.10 | 0.05 | 1.62 |
| 0.3.13 | 2 | marked | 1214 | 10.142 | 8.40 | 0.13 | 1.97 |
| 0.3.13 | 2 | marked | 1283 | 10.717 | 8.36 | 0.07 | 1.79 |
| 0.3.13 | 2 | marked | 1349 | 11.275 | 7.35 | 0.06 | 1.68 |
| 0.3.13 | 3 | native | 42 | 0.350 | 15.72 | — | — |
| 0.3.13 | 3 | native | 301 | 2.507 | 15.07 | 0.73 | — |
| 0.3.13 | 3 | native | 482 | 4.015 | 15.13 | 6.82 | — |
| 0.3.13 | 3 | native | 800 | 6.665 | 14.87 | 2.78 | — |
| 0.3.13 | 3 | native | 1014 | 8.446 | 12.62 | 0.05 | — |
| 0.3.13 | 3 | native | 1258 | 10.485 | 18.25 | 9.89 | — |
| 0.3.13 | 3 | native | 1369 | 11.416 | 15.12 | 2.06 | — |
| 0.3.13 | 3 | marked | 283 | 2.357 | 15.61 | 5.21 | 1.20 |
| 0.3.13 | 3 | marked | 481 | 4.000 | 8.29 | 0.05 | 6.92 |
| 0.3.13 | 3 | marked | 483 | 4.021 | 6.03 | 4.33 | 1.96 |
| 0.3.13 | 3 | marked | 639 | 5.317 | 8.40 | 0.04 | 1.28 |
| 0.3.13 | 3 | marked | 782 | 6.513 | 13.07 | 0.43 | 1.59 |
| 0.3.13 | 3 | marked | 1067 | 8.889 | 13.73 | 2.42 | 1.29 |
| 0.3.13 | 3 | marked | 1138 | 9.477 | 10.39 | 0.07 | 1.45 |
| 0.3.13 | 3 | marked | 1374 | 11.465 | 23.15 | 14.33 | 1.56 |

In 0.3.12, callback 109 followed a long UI dispatch and 481 coincided with the first expansion. Marker 481 also fell at expansion. After markers 601, 722 and 843, a second paint request arrived about 6 ms later without another compositor dispatch. Marker 604 spent most of a refresh interval reaching paint. Missing IDs cannot distinguish coalesced presentation from a late reader.

In 0.3.13, Island region changes rely on the scheduled draw and avoid a redundant Windows repaint. Clip and resize events are recorded independently. Run 1 measures the scheduling change alone. Run 2 includes the transparent window changes. Run 3 raises the priority of the compositor signal worker and covers sustained dock animation in the UI scheduling guard. These sequential runs have different background loads. The archived results establish observations under those conditions only.

Reproduce with `python scripts/delivery-report.py` from the repository root.
