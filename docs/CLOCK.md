# Compositor clock comparison · 0.3.11

Each 12-second run uses the same secondary 3840 × 2160 output at 120 Hz,
six pinned apps and three four-second interactions. The order reverses in
the second pass. Native runs do not read pixels. Marked runs use the same
Desktop Duplication reader and sequence strip on both builds. CPU percentages
are machine-wide samples before and after each run, not averages.
The first candidate predates the media and package icon changes. The second
includes them. The 0.3.10 reference binary is identical in both passes.

| Pass | Version | Mode | CPU % | Calls/s | Median ms | p95 ms | Max ms | Over 12.5 ms | Unconfirmed / requested |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.3.10 | native | 68 → 65 | 119.75 | 8.341 | 10.475 | 17.024 | 13 | — |
| 1 | 0.3.11 | native | 76 → 66 | 119.17 | 8.332 | 9.093 | 58.243 | 5 | — |
| 1 | 0.3.11 | marked | 68 → 74 | 118.83 | 8.336 | 9.294 | 34.015 | 13 | 3 / 1426 |
| 1 | 0.3.10 | marked | 74 → 83 | 116.25 | 8.431 | 12.448 | 35.979 | 68 | 173 / 1395 |
| 2 | 0.3.11 | native | 71 → 52 | 119.33 | 8.333 | 9.147 | 18.909 | 9 | — |
| 2 | 0.3.10 | native | 77 → 94 | 116.00 | 8.401 | 11.718 | 32.194 | 54 | — |
| 2 | 0.3.10 | marked | 87 → 80 | 112.17 | 8.460 | 13.906 | 49.874 | 110 | 234 / 1346 |
| 2 | 0.3.11 | marked | 88 → 87 | 119.00 | 8.335 | 9.183 | 34.325 | 12 | 9 / 1428 |

## Pooled results

Intervals are calculated within each run. Counts exclude the time between runs.

| Version | Native intervals over 12.5 ms | Native p95 ms | Native max ms | Marked IDs seen | Unconfirmed | Missing rate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.10 | 67 | 10.860 | 32.194 | 2334 | 407 | 14.85% |
| 0.3.11 | 14 | 9.128 | 58.243 | 2842 | 12 | 0.42% |

## Remaining 0.3.11 outliers

The longest native gap increased in the first pass despite fewer late
callbacks. Compare both run orders above before drawing conclusions.

| Pass | Native callback | Scene | Elapsed s | Gap ms |
| --- | ---: | --- | ---: | ---: |
| 1 | 102 | Dock | 0.846 | 12.616 |
| 1 | 147 | Dock | 1.226 | 18.119 |
| 1 | 481 | Expansion | 4.022 | 21.287 |
| 1 | 714 | Expansion | 5.972 | 13.430 |
| 1 | 1318 | Pages | 11.059 | 58.243 |
| 2 | 33 | Dock | 0.274 | 15.901 |
| 2 | 388 | Dock | 3.240 | 14.712 |
| 2 | 481 | Expansion | 4.020 | 18.909 |
| 2 | 482 | Expansion | 4.033 | 13.441 |
| 2 | 600 | Expansion | 5.022 | 13.074 |
| 2 | 670 | Expansion | 5.615 | 14.663 |
| 2 | 883 | Expansion | 7.398 | 14.084 |
| 2 | 953 | Expansion | 7.993 | 17.910 |
| 2 | 1237 | Pages | 10.365 | 14.725 |

| Pass | Unconfirmed marker | Scene | Callback to paint ms | Next paint ms |
| --- | ---: | --- | ---: | ---: |
| 1 | 138 | Dock | 1.060 | 1.232 |
| 1 | 476 | Expansion | 6.013 | 11.891 |
| 1 | 561 | Expansion | 1.424 | 8.154 |
| 2 | 255 | Dock | 2.275 | 1.375 |
| 2 | 326 | Dock | 1.046 | 9.705 |
| 2 | 397 | Dock | 0.956 | 8.934 |
| 2 | 477 | Expansion | 8.902 | 15.246 |
| 2 | 714 | Expansion | 3.018 | 7.719 |
| 2 | 717 | Expansion | 3.011 | 7.899 |
| 2 | 888 | Expansion | 9.527 | 3.199 |
| 2 | 1102 | Pages | 0.741 | 5.632 |
| 2 | 1387 | Pages | 1.017 | 5.880 |

The clock worker waits for the [Windows compositor clock](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-dcompositionwaitforcompositorclock).
It retries one early signal and falls back to DWM on failure. No timer
resolution changes or busy waiting are used. Short runs under changing
load cannot isolate the effect of scheduling from all other processes.
An output ID is evidence at the Windows desktop surface, not optical proof
of a panel refresh. An absent ID is inconclusive.

## Unconfirmed IDs in the archived 0.3.10 run

This section uses the [original capture](benchmarks/output-0.3.10) separately from the
paired runs. Paint delay measures the time from the GPUI callback to painting
the marker. The output bracket spans the first sightings of the preceding
and following IDs. It includes time when the desktop may have repeated an ID.
The time base is derived from the recorded performance counter.

| ID | Scene | Paint delay ms | Next paint ms | Output bracket ms | Timing observation |
| ---: | --- | ---: | ---: | ---: | --- |
| 120 | Dock | 0.881 | 2.314 | 14.251 | Under half a period |
| 333 | Dock | 0.820 | 2.384 | 12.145 | Under half a period |
| 472 | Expansion | 4.572 | 10.518 | 29.776 | Expansion boundary |
| 600 | Expansion | 70.132 | 4.558 | 81.596 | Paint delay > one period |
| 608 | Expansion | 3.012 | 3.560 | 17.991 | Under half a period |
| 610 | Expansion | 2.520 | 4.055 | 16.050 | Under half a period |
| 614 | Expansion | 1.384 | 4.340 | 15.285 | Under one period |
| 678 | Expansion | 1.039 | 3.157 | 15.332 | Under half a period |
| 692 | Expansion | 1.077 | 3.566 | 14.736 | Under half a period |
| 702 | Expansion | 2.242 | 2.710 | 5.832 | Under half a period |
| 710 | Expansion | 1.943 | 7.031 | 15.051 | Under one period |
| 715 | Expansion | 1.552 | 7.079 | 16.667 | Under one period |
| 721 | Expansion | 1.987 | 4.574 | 15.366 | Under one period |
| 732 | Expansion | 1.296 | 3.716 | 15.105 | Under half a period |
| 784 | Expansion | 2.302 | 3.413 | 11.509 | Under half a period |
| 822 | Expansion | 1.155 | 4.587 | 10.423 | Under one period |
| 824 | Expansion | 1.664 | 3.604 | 13.533 | Under half a period |
| 867 | Expansion | 1.528 | 5.006 | 15.551 | Under one period |
| 878 | Expansion | 1.649 | 6.015 | 16.433 | Under one period |
| 892 | Expansion | 1.501 | 3.060 | 14.249 | Under half a period |
| 912 | Expansion | 1.014 | 5.069 | 15.556 | Under one period |
| 927 | Expansion | 1.034 | 5.313 | 14.323 | Under one period |
| 1034 | Pages | 2.495 | 3.297 | 14.094 | Under half a period |
| 1105 | Pages | 1.128 | 3.165 | 15.094 | Under half a period |
| 1124 | Pages | 0.903 | 3.907 | 13.779 | Under half a period |
| 1181 | Pages | 3.051 | 4.868 | 16.656 | Under one period |
| 1224 | Pages | 1.056 | 4.301 | 13.905 | Under one period |
| 1304 | Pages | 1.293 | 4.297 | 15.438 | Under one period |
| 1320 | Pages | 1.173 | 2.244 | 6.829 | Under half a period |
| 1345 | Pages | 1.080 | 3.478 | 13.442 | Under half a period |
| 1379 | Pages | 1.111 | 3.396 | 15.742 | Under half a period |
| 1390 | Pages | 0.886 | 7.082 | 14.905 | Under one period |
| 1393 | Pages | 1.499 | 2.259 | 13.043 | Under half a period |

All 33 IDs reached the paint callback. For 18 of them another ID was
painted within half a refresh period, compared with 3 of the 1386
comparable observed pairs. ID 472 was at the first expansion. ID 600 had
a 70 ms paint delay. The remaining 13 had a following paint between half
and one period later. These timing observations do not prove any single cause.

Replay with `python scripts/clock-report.py` from the source checkout or portable
folder. [Paired records](benchmarks/clock-0.3.11/runs.json.gz) include build hashes,
counter samples and output IDs. [Previous records](benchmarks/output-0.3.10)
are unchanged.
