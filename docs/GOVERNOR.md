# 120 Hz scheduling experiments

The earlier [Windows stack sample](SCHEDULER.md) established the quantum-end path. In the same trace, one thread called NtSetInformationJobObject during one scheduling-group insertion and two CPU-rate changes. Its process and thread matched a local CPU governor service that started before the trace. Those three samples alone cannot attribute a recurring kernel transition to the caller. The trace and identifiers remain private.

## Service crossover

On the same Windows boot, the same RustBar visual-test executable ran before a supervised service stop, during the stop and after restart. The stop lasted about 46 seconds. The installed dock stayed open. The primary display stayed at 60 Hz. The secondary ran at 3840 × 2160 and 120 Hz during measurements and returned to 60 Hz. No configuration changes were made to the governor. This test does not remove previously created Windows jobs.

The [independent probe](../scripts/clock-control.cpp) samples 16 logical processors in 40 ms windows around 110 ms in the previously identified 593.75 ms period, then again half a period later. The table shows the median of the largest counter gaps per processor per window over 16 periods. A zero-length missed window is counted separately.

| Service | Predicted ms | Control ms | Missed windows |
| --- | ---: | ---: | ---: |
| before | 2.683 | 0.825 | 1 |
| off | 4.006 | 0.935 | 3 |
| restored | 3.192 | 1.060 | 4 |

The excess gap persisted while the service was stopped. Active calls by this service are not necessary for the observed timing pattern in this session. The experiment cannot rule out effects of existing scheduling groups or uncontrolled background load.

## Frame timing

The first six passes are the service crossover. A separate comparison used a preferred processor for the compositor wait thread based on the UI processor at launch. This hint does not pin threads. A and B reverse the native run order. The hint gave conflicting results and was removed. The final comparison ran 0.3.17 then 0.3.18 for native timing and reversed the order for the marked passes. The previously installed dock was no longer open. The 0.3.18 motion clock limits repayment of deferred spring time after consecutive stalls. It does not change the measured callback timestamps. Each pass lasts 12 seconds. The late threshold remains 12.5 ms. Phase uses the original 100–120 ms band and this boot's 10 MHz counter. Marked runs use Desktop Duplication and have their own timing distribution.

| Pass | Mode | Calls | p95 ms | Peak ms | Late | In band | Unseen | CPU % before/after |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| before | native | 1436 | 8.98 | 18.71 | 10 | 9 | — | — |
| before | marked | 1437 | 9.19 | 18.11 | 12 | 10 | 27 | — |
| off | native | 1434 | 9.08 | 25.92 | 11 | 7 | — | — |
| off | marked | 1435 | 9.07 | 19.90 | 13 | 10 | 37 | — |
| restored | native | 1438 | 8.86 | 18.52 | 8 | 7 | — | — |
| restored | marked | 1435 | 8.90 | 18.21 | 12 | 12 | 14 | — |
| hintA | native | 1438 | 8.97 | 20.34 | 8 | 6 | — | 73/85 |
| hintA | marked | 1437 | 8.91 | 18.57 | 11 | 10 | 27 | 57/60 |
| stockA | native | 1433 | 8.92 | 23.61 | 13 | 12 | — | 91/97 |
| stockA | marked | 1434 | 9.02 | 19.75 | 11 | 10 | 24 | 56/59 |
| stockB | native | 1435 | 9.12 | 20.71 | 13 | 12 | — | 90/62 |
| hintB | native | 1437 | 9.22 | 19.35 | 14 | 13 | — | 74/40 |
| 0.3.17 repeat | native | 1439 | 8.86 | 19.40 | 6 | 5 | — | 90/87 |
| 0.3.17 repeat | marked | 1440 | 8.79 | 16.11 | 7 | 7 | 10 | 97/82 |
| 0.3.18 final | native | 1440 | 8.95 | 16.62 | 8 | 7 | — | 100/66 |
| 0.3.18 final | marked | 1437 | 8.89 | 21.27 | 13 | 10 | 10 | 56/91 |

CPU readings are snapshots at the ends of each test, not a controlled workload. Changes in callback counts cannot be attributed to the animation code. The comparison does not certify zero stalls.

## Four missing output markers from 0.3.17

Times are in milliseconds. Each missing ID had a paint record. Negative offsets mean paint preceded the last output timestamp that still showed its predecessor. The final column is the accumulated desktop update count for the first observed successor.

| ID | Paint minus previous output | Next paint interval | Output gap | Accumulated |
| --- | ---: | ---: | ---: | ---: |
| 480 | -5.83 | 4.16 | 8.81 | 1 |
| 500 | 1.66 | 4.07 | 13.97 | 1 |
| 785 | 1.77 | 2.34 | 10.48 | 1 |
| 1213 | -7.89 | 6.41 | 2.57 | 1 |

For 480 and 1213 both paints occurred before the previous output timestamp. For 500 and 785 the two paints fell between output timestamps. Each successor reports one update. No double accumulation was recorded there. Neither paint nor an output sample proves physical scanout.

Replay with `python -X utf8 scripts/governor-report.py`. The replay only reads archive files.
