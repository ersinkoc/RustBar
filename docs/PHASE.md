# Interrupt timing and frame delivery

The 0.3.15 audit identified a 100–120 ms band in a 593.75 ms period. This replay keeps that exact hypothesis and the 12.5 ms callback threshold. The 10 MHz performance counter is specific to these recordings. The phase origin depends on this Windows boot.

## Paired frame measurements

Each run covers 12 seconds on a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. CPU samples bracket the run. The separate marked pass reads a sequence marker using Desktop Duplication.

| Build | Mode | CPU % | Calls | p95 ms | Peak ms | Long | In band | Unseen |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.15 archive | native | 55/10 | 1440 | 8.69 | 15.33 | 4 | 4 | — |
| 0.3.15 archive | marked | 28/27 | 1440 | 8.70 | 13.67 | 2 | 2 | 1 |
| 0.3.15 · 1 | native | 30/23 | 1439 | 8.75 | 16.34 | 5 | 4 | — |
| 0.3.15 · 1 | marked | 13/12 | 1440 | 8.80 | 15.75 | 3 | 2 | 9 |
| 0.3.16 · 2 | native | 38/19 | 1439 | 8.77 | 18.99 | 5 | 5 | — |
| 0.3.16 · 2 | marked | 4/15 | 1439 | 8.84 | 18.38 | 7 | 6 | 18 |
| 0.3.16 · 3 | native | 43/20 | 1439 | 8.88 | 17.62 | 3 | 3 | — |
| 0.3.16 · 3 | marked | 32/42 | 1439 | 8.84 | 19.43 | 4 | 4 | 3 |

## Independent CPU probes

The probe starts one ordinary thread on every other available logical processor. Each polls a counter for 40 ms around the expected phase, then repeats half a period later. The recorded maximum gap includes preemption and interrupts. The threads do not call the compositor or sleep inside the sampling window. Affinity is confined to the short-lived probe process. Missed starts mean the thread woke after the entire sampling window. They remain in the archive and are excluded from the median.

| Capture | Window | Threads | Median largest gap ms | Missed starts | Rounds with a majority overlapping for at least 1 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| cores-active | predicted | 16 | 1.714 | 0 | 15/16 |
| cores-active | control | 16 | 0.102 | 3 | 0/16 |
| cores-closed | predicted | 16 | 1.758 | 2 | 16/16 |
| cores-closed | control | 16 | 0.143 | 0 | 0/16 |

With RustBar closed the independent 2 ms timer captured 5,374 completions. 12 of 18 waits above 5 ms ended in the predicted phase. Its longest interval was 11.74 ms. Both screens were at 60 Hz. The active probe sampled while the installed 0.3.15 instance was running. The closed probe repeated after it exited.

Run 1 uses the previous visual build. Run 2 shares the spring transition coefficients across the dock. Run 3 also limits update-region validation to paint events. The installed dock was open during runs 1 and 2, then closed for run 3. Host load and capture conditions differ. Counts are observations, not estimates of isolated code effects.


## Long intervals

Milliseconds. A dash means no ordered pair in the interval. Each row uses the last matching event.

| Build | Mode | ID | Phase | Interval | Previous to wake | Post to dispatch | Dispatch to call |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.15 archive | native | 184 | 108.52 | 13.39 | 13.25 | 0.09 | 0.05 |
| 0.3.15 archive | native | 540 | 108.51 | 15.33 | 9.76 | 5.48 | 0.08 |
| 0.3.15 archive | native | 896 | 105.27 | 13.85 | 9.20 | 4.57 | 0.07 |
| 0.3.15 archive | native | 968 | 110.98 | 13.49 | 10.47 | 2.94 | 0.07 |
| 0.3.15 archive | marked | 298 | 109.57 | 13.67 | 13.59 | 0.04 | 0.04 |
| 0.3.15 archive | marked | 940 | 115.37 | 13.02 | 9.10 | 0.04 | 3.87 |
| 0.3.15 · 1 | native | 130 | 108.54 | 15.07 | 14.95 | 0.05 | 0.07 |
| 0.3.15 · 1 | native | 202 | 112.81 | 13.04 | 10.61 | 2.37 | 0.06 |
| 0.3.15 · 1 | native | 486 | 108.40 | 16.34 | 14.20 | 1.98 | 0.17 |
| 0.3.15 · 1 | native | 917 | 142.69 | 13.53 | 8.26 | 5.12 | 0.14 |
| 0.3.15 · 1 | native | 1340 | 104.53 | 12.70 | 11.31 | 1.35 | 0.03 |
| 0.3.15 · 1 | marked | 926 | 85.24 | 15.75 | 7.63 | 7.68 | 0.45 |
| 0.3.15 · 1 | marked | 1000 | 106.85 | 14.82 | 8.02 | 6.59 | 0.20 |
| 0.3.15 · 1 | marked | 1428 | 108.78 | 12.68 | 10.09 | 2.23 | 0.32 |
| 0.3.16 · 2 | native | 117 | 113.08 | 16.79 | 12.12 | 4.58 | 0.08 |
| 0.3.16 · 2 | native | 330 | 111.33 | 12.82 | 8.44 | 4.32 | 0.05 |
| 0.3.16 · 2 | native | 615 | 114.16 | 15.54 | 13.23 | 0.33 | 1.98 |
| 0.3.16 · 2 | native | 899 | 109.28 | 18.99 | 16.58 | — | 3.03 |
| 0.3.16 · 2 | native | 1256 | 110.11 | 13.38 | 10.09 | 3.12 | 0.17 |
| 0.3.16 · 2 | marked | 107 | 103.48 | 12.66 | 12.56 | 0.05 | 0.04 |
| 0.3.16 · 2 | marked | 250 | 111.79 | 16.66 | 8.12 | 8.25 | 0.28 |
| 0.3.16 · 2 | marked | 321 | 106.06 | 12.97 | 9.64 | 3.21 | 0.12 |
| 0.3.16 · 2 | marked | 392 | 106.60 | 15.59 | 9.50 | 5.53 | 0.56 |
| 0.3.16 · 2 | marked | 433 | 446.21 | 13.40 | 8.03 | 4.58 | 0.78 |
| 0.3.16 · 2 | marked | 606 | 111.48 | 18.38 | 8.64 | 9.19 | 0.54 |
| 0.3.16 · 2 | marked | 1246 | 104.41 | 13.12 | 11.54 | 1.50 | 0.07 |
| 0.3.16 · 3 | native | 199 | 109.12 | 17.62 | 17.52 | 0.08 | 0.01 |
| 0.3.16 · 3 | native | 483 | 105.57 | 13.93 | 13.64 | 0.25 | 0.03 |
| 0.3.16 · 3 | native | 1338 | 107.00 | 15.10 | 8.29 | 6.78 | 0.02 |
| 0.3.16 · 3 | marked | 355 | 111.03 | 12.51 | 12.38 | 0.07 | 0.05 |
| 0.3.16 · 3 | marked | 497 | 113.88 | 19.43 | 19.38 | 4.24 | 0.02 |
| 0.3.16 · 3 | marked | 710 | 110.88 | 14.30 | 10.84 | 3.44 | 0.01 |
| 0.3.16 · 3 | marked | 1423 | 116.90 | 15.88 | 14.15 | 1.70 | 0.02 |

## Unobserved IDs

| Build | ID | Phase ms | Call to paint ms | Next paint ms | Reader gap ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.3.15 archive | 298 | 109.57 | 0.55 | 3.23 | 13.70 |
| 0.3.15 · 1 | 358 | 93.68 | 0.71 | 8.84 | 16.24 |
| 0.3.15 · 1 | 481 | 525.57 | 6.30 | 5.24 | 5.07 |
| 0.3.15 · 1 | 727 | 200.07 | 1.27 | 8.59 | 16.80 |
| 0.3.15 · 1 | 926 | 85.24 | 1.37 | 1.71 | 13.45 |
| 0.3.15 · 1 | 929 | 106.12 | 3.39 | 5.43 | 6.21 |
| 0.3.15 · 1 | 954 | 311.30 | 1.42 | 7.78 | 4.41 |
| 0.3.15 · 1 | 958 | 343.96 | 1.41 | 8.41 | 4.09 |
| 0.3.15 · 1 | 964 | 393.91 | 1.07 | 8.74 | 5.11 |
| 0.3.15 · 1 | 968 | 427.65 | 1.33 | 8.03 | 5.81 |
| 0.3.16 · 2 | 36 | 101.59 | 2.07 | 9.47 | 14.16 |
| 0.3.16 · 2 | 250 | 111.79 | 0.83 | 2.08 | 11.35 |
| 0.3.16 · 2 | 279 | 345.04 | 0.69 | 8.34 | 16.82 |
| 0.3.16 · 2 | 392 | 106.60 | 0.72 | 1.04 | 11.80 |
| 0.3.16 · 2 | 431 | 426.48 | 0.96 | 6.11 | 17.53 |
| 0.3.16 · 2 | 463 | 97.22 | 0.61 | 8.40 | 12.85 |
| 0.3.16 · 2 | 481 | 247.24 | 7.29 | 5.61 | 10.98 |
| 0.3.16 · 2 | 482 | 257.45 | 2.69 | 6.28 | 10.98 |
| 0.3.16 · 2 | 521 | 580.71 | 1.76 | 8.24 | 15.85 |
| 0.3.16 · 2 | 537 | 120.14 | 1.14 | 8.65 | 4.40 |
| 0.3.16 · 2 | 541 | 153.63 | 2.47 | 6.86 | 5.42 |
| 0.3.16 · 2 | 662 | 576.46 | 1.21 | 8.54 | 18.34 |
| 0.3.16 · 2 | 748 | 109.21 | 2.06 | 5.64 | 12.10 |
| 0.3.16 · 2 | 917 | 326.53 | 0.91 | 8.24 | 16.50 |
| 0.3.16 · 2 | 981 | 266.06 | 0.75 | 8.31 | 16.80 |
| 0.3.16 · 2 | 990 | 341.12 | 0.80 | 8.22 | 16.79 |
| 0.3.16 · 2 | 1246 | 104.41 | 1.03 | 2.96 | 3.20 |
| 0.3.16 · 2 | 1317 | 97.51 | 0.90 | 8.90 | 17.72 |
| 0.3.16 · 3 | 9 | 192.19 | 0.62 | 8.74 | 16.05 |
| 0.3.16 · 3 | 73 | 131.76 | 0.67 | 8.09 | 16.73 |
| 0.3.16 · 3 | 1423 | 116.90 | 1.65 | 1.41 | 10.71 |

For 0.3.15, 184 started with a late clock wake. IDs 540, 896 and 968 also had dispatch delays. In the separate marked recording the clock woke 13.59 ms after callback 297. ID 298 reached paint and its successor followed 3.23 ms later. The reader saw 297 and 299. The trace cannot distinguish a superseded frame from an unobserved one.

The third run recorded late native callbacks 199, 483 and 1338. The first two waited 17.52 and 13.64 ms for clock wake. Callback 1338 took 6.78 ms from post to dispatch. The separate marked pass missed IDs 9, 73 and 1423. Only 1423 fell within the phase band.

Cross-processor pauses also occur without a RustBar render loop on those threads. The recordings do not identify a specific driver, prove physical scanout or justify excluding slow intervals. Run `python scripts/phase-report.py` to reproduce the tables.
