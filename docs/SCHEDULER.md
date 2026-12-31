# Windows scheduling group transitions and 120 Hz frame delivery

The 0.3.15 audit identified a 100–120 ms band in a 593.75 ms period. This replay keeps that exact hypothesis and the 12.5 ms callback threshold. The 10 MHz performance counter is specific to these recordings. The phase origin depends on this Windows boot.

## Paired frame measurements

Each run covers 12 seconds on a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. CPU samples bracket the run. The separate marked pass reads a sequence marker using Desktop Duplication.

| Build | Mode | CPU % | Calls | p95 ms | Peak ms | Long | In band | Unseen |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.16 archive | native | 43/20 | 1439 | 8.88 | 17.62 | 3 | 3 | — |
| 0.3.16 archive | marked | 32/42 | 1439 | 8.84 | 19.43 | 4 | 4 | 3 |
| 0.3.16 · 1 | native | 43/32 | 1440 | 8.79 | 15.56 | 4 | 4 | — |
| 0.3.16 · 1 | marked | 8/39 | 1440 | 8.62 | 13.95 | 3 | 3 | 0 |
| 0.3.17 · 2 | native | 45/34 | 1439 | 8.50 | 19.13 | 5 | 4 | — |
| 0.3.17 · 2 | marked | 13/19 | 1440 | 8.57 | 14.87 | 4 | 4 | 5 |
| 0.3.17 · 3 | native | 59/34 | 1439 | 8.67 | 16.06 | 6 | 6 | — |
| 0.3.17 · 3 | marked | 26/47 | 1438 | 8.66 | 18.12 | 6 | 5 | 7 |
| 0.3.17 · 4 | native | 57/35 | 1439 | 8.66 | 16.29 | 2 | 2 | — |
| 0.3.17 · 4 | marked | 34/54 | 1439 | 8.63 | 17.69 | 3 | 3 | 4 |

## Kernel sampling

A separate local Windows Performance Recorder session sampled CPU call stacks and recorded clock interrupts, ISR and DPC events. The trace reported zero lost events. Kernel sample locations were matched to public symbols for the installed Windows kernel. Only counts per complete period are included. No raw ETL, stack addresses or process identifiers are distributed.

All 1,014 samples at `KiTransitionSchedulingGroupGeneration` followed this call chain, from caller to callee.

`KiQuantumEnd → KiGroupSchedulingQuantumEnd → KiGroupSchedulingGenerationEnd → KiTransitionSchedulingGroupGeneration`

All 32 logical processors appeared in each of the 21 complete periods. 176 samples included the idle loop. 897 fell between 95 and 120 ms, a wider descriptive range than the original 100–120 ms callback band. These are sample counts, not invocation counts. The immediate trigger is the scheduler's end-of-generation path at quantum end. No particular application, driver or scheduling policy was established as its upstream cause.

The control executable is the 0.3.16 visual build. Trial 2 used direct clock dispatch. Trial 3 requested the Windows Games multimedia scheduling profile during animation. Neither trial improved the count of late callbacks and both were reverted. Trial 4 keeps the original Windows dispatch and priority. A separate motion clock limits the extra spring travel after an isolated late frame and repays the deferred time on the next step. It never schedules synthetic callbacks or changes the measurements. The maximum deferral is half the median period of the last seven accepted intervals.


## Long intervals

Milliseconds. A dash means no ordered pair in the interval. Each row uses the last matching event.

| Build | Mode | ID | Phase | Interval | Previous to wake | Post to dispatch | Dispatch to call |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.16 archive | native | 199 | 109.12 | 17.62 | 17.52 | 0.08 | 0.01 |
| 0.3.16 archive | native | 483 | 105.57 | 13.93 | 13.64 | 0.25 | 0.03 |
| 0.3.16 archive | native | 1338 | 107.00 | 15.10 | 8.29 | 6.78 | 0.02 |
| 0.3.16 archive | marked | 355 | 111.03 | 12.51 | 12.38 | 0.07 | 0.05 |
| 0.3.16 archive | marked | 497 | 113.88 | 19.43 | 19.38 | 4.24 | 0.02 |
| 0.3.16 archive | marked | 710 | 110.88 | 14.30 | 10.84 | 3.44 | 0.01 |
| 0.3.16 archive | marked | 1423 | 116.90 | 15.88 | 14.15 | 1.70 | 0.02 |
| 0.3.16 · 1 | native | 359 | 109.94 | 15.56 | 12.35 | 3.19 | 0.02 |
| 0.3.16 · 1 | native | 786 | 104.63 | 14.26 | 8.25 | 5.99 | 0.02 |
| 0.3.16 · 1 | native | 929 | 108.60 | 13.95 | 11.47 | 2.46 | 0.01 |
| 0.3.16 · 1 | native | 1428 | 109.64 | 12.67 | 9.50 | 3.15 | 0.01 |
| 0.3.16 · 1 | marked | 292 | 116.75 | 13.95 | 9.25 | 4.68 | 0.01 |
| 0.3.16 · 1 | marked | 576 | 108.28 | 13.74 | 9.28 | 4.44 | 0.01 |
| 0.3.16 · 1 | marked | 932 | 105.19 | 12.52 | 12.20 | 0.29 | 0.02 |
| 0.3.17 · 2 | native | 471 | 148.23 | 13.54 | 8.33 | 5.18 | 0.02 |
| 0.3.17 · 2 | native | 965 | 108.43 | 13.08 | 12.55 | 0.51 | 0.01 |
| 0.3.17 · 2 | native | 1036 | 109.20 | 15.94 | 8.59 | 7.32 | 0.02 |
| 0.3.17 · 2 | native | 1107 | 110.31 | 19.13 | 11.52 | 7.58 | 0.02 |
| 0.3.17 · 2 | native | 1249 | 107.95 | 12.57 | 8.37 | 4.18 | 0.01 |
| 0.3.17 · 2 | marked | 485 | 110.08 | 14.17 | 10.71 | 3.45 | 0.01 |
| 0.3.17 · 2 | marked | 556 | 107.36 | 13.58 | 9.51 | 4.05 | 0.01 |
| 0.3.17 · 2 | marked | 1269 | 113.13 | 14.87 | 9.07 | 5.80 | 0.01 |
| 0.3.17 · 2 | marked | 1411 | 108.54 | 14.44 | 8.28 | 6.13 | 0.02 |
| 0.3.17 · 3 | native | 83 | 106.76 | 13.78 | 12.37 | 1.37 | 0.03 |
| 0.3.17 · 3 | native | 368 | 108.81 | 15.78 | 13.18 | 2.57 | 0.02 |
| 0.3.17 · 3 | native | 581 | 111.24 | 16.06 | 8.25 | 7.80 | 0.01 |
| 0.3.17 · 3 | native | 652 | 105.85 | 12.68 | 10.58 | 2.09 | 0.01 |
| 0.3.17 · 3 | native | 723 | 105.94 | 14.87 | 14.81 | 0.04 | 0.01 |
| 0.3.17 · 3 | native | 1008 | 105.88 | 14.70 | 8.20 | 6.46 | 0.03 |
| 0.3.17 · 3 | marked | 71 | 113.89 | 18.12 | 9.59 | 8.51 | 0.02 |
| 0.3.17 · 3 | marked | 212 | 109.09 | 17.46 | 16.57 | 7.67 | 0.02 |
| 0.3.17 · 3 | marked | 496 | 104.32 | 12.56 | 11.07 | 1.46 | 0.02 |
| 0.3.17 · 3 | marked | 995 | 111.80 | 17.84 | 9.30 | 8.51 | 0.02 |
| 0.3.17 · 3 | marked | 1296 | 248.44 | 12.64 | 8.24 | 4.38 | 0.01 |
| 0.3.17 · 3 | marked | 1350 | 107.98 | 15.96 | 9.99 | 5.92 | 0.04 |
| 0.3.17 · 4 | native | 635 | 106.79 | 14.36 | 10.58 | 3.75 | 0.01 |
| 0.3.17 · 4 | native | 1205 | 108.88 | 16.29 | 10.01 | 6.25 | 0.02 |
| 0.3.17 · 4 | marked | 430 | 110.77 | 17.69 | 16.56 | 7.92 | 0.03 |
| 0.3.17 · 4 | marked | 500 | 105.12 | 14.05 | 8.18 | 5.83 | 0.03 |
| 0.3.17 · 4 | marked | 785 | 107.56 | 16.44 | 10.68 | 5.72 | 0.03 |

## Unobserved IDs

| Build | ID | Phase ms | Call to paint ms | Next paint ms | Reader gap ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.3.16 archive | 9 | 192.19 | 0.62 | 8.74 | 16.05 |
| 0.3.16 archive | 73 | 131.76 | 0.67 | 8.09 | 16.73 |
| 0.3.16 archive | 1423 | 116.90 | 1.65 | 1.41 | 10.71 |
| 0.3.17 · 2 | 199 | 95.76 | 0.54 | 8.48 | 11.98 |
| 0.3.17 · 2 | 413 | 98.39 | 0.42 | 10.33 | 2.82 |
| 0.3.17 · 2 | 481 | 70.90 | 7.49 | 5.63 | 9.07 |
| 0.3.17 · 2 | 485 | 110.08 | 3.16 | 2.23 | 10.11 |
| 0.3.17 · 2 | 841 | 102.31 | 3.45 | 10.30 | 5.47 |
| 0.3.17 · 3 | 480 | 560.46 | 6.80 | 4.27 | 7.90 |
| 0.3.17 · 3 | 852 | 98.11 | 7.23 | 6.44 | 7.33 |
| 0.3.17 · 3 | 911 | 589.87 | 1.50 | 8.25 | 2.92 |
| 0.3.17 · 3 | 1138 | 114.81 | 1.23 | 9.12 | 3.66 |
| 0.3.17 · 3 | 1258 | 521.22 | 1.08 | 9.26 | 3.50 |
| 0.3.17 · 3 | 1279 | 102.47 | 4.44 | 7.08 | 9.33 |
| 0.3.17 · 3 | 1350 | 107.98 | 1.52 | 1.80 | 11.54 |
| 0.3.17 · 4 | 480 | 526.54 | 6.32 | 4.16 | 8.81 |
| 0.3.17 · 4 | 500 | 105.12 | 1.77 | 4.07 | 13.97 |
| 0.3.17 · 4 | 785 | 107.56 | 2.49 | 2.34 | 10.48 |
| 0.3.17 · 4 | 1213 | 105.39 | 1.28 | 6.41 | 2.57 |

For the archived 0.3.16 run the first two late callbacks were dominated by clock wake and the third waited 6.78 ms for UI dispatch. In its marked run the next output samples after 9 and 73 each had two accumulated desktop updates. For 1423 the next paint followed after just 1.41 ms. All reached paint. A reader gap is insufficient to determine whether a specific frame reached physical scanout.

The final run recorded late callbacks 635 and 1205. Both were in the original phase band. The marked run had four unobserved IDs, including 480 outside that band. The 0.3.16 repeat observed every output marker despite four late callbacks in the independent native run. These outcomes measure different stages.

Neither the native nor the marked runs control machine load. The observations are not a guarantee of zero stalls. See the [previous independent CPU controls](PHASE.md) and [DXGI frame information](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/ns-dxgi1_2-dxgi_outdupl_frame_info). Replay with `python scripts/scheduler-report.py` from the repository root.
