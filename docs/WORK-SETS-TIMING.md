# Work Sets timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 287 | 12.964 | 108.115 | 8.869 | 8.880 | 12.953 | 0.778 |
| 1 | 358 | 12.995 | 106.092 | 11.377 | 11.395 | 12.971 | 0.681 |
| 1 | 501 | 13.890 | 111.152 | 13.575 | 13.600 | 13.881 | 5.174 |
| 1 | 999 | 12.670 | 103.856 | 12.533 | 12.623 | 12.650 | 1.140 |
| 1 | 1142 | 14.455 | 110.504 | 10.400 | 12.440 | 14.434 | 14.209 |
| 2 | 131 | 15.131 | 111.847 | 14.851 | 14.865 | 15.113 | 0.547 |

IDs 501, 999 and 131 exceeded the deadline by first wake. Event delivery
took 4.072 ms at 287 and 1.575 ms at 358. At 1142 the previous draw
returned at 14.209 ms. Posting took 2.030 ms and overlapped rendering.
These spans include scheduling. They do not identify a single driver.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 503 | 112.379 | 3.762 | 2.625 | 9.526 | 1 |
| 870 | 195.966 | 1.580 | 10.657 | 17.127 | 1 |
| 1358 | 109.352 | 1.246 | 4.988 | 3.784 | 1 |

All three reached paint. IDs 503 and 1358 were painted in the scheduler
band and followed by another paint within 5 ms. ID 870 was outside that
band, with a 17.127 ms gap between surrounding output samples. Each first
successor reported one update. This cannot prove physical scanout.

## Clock change

A single rendering window can now receive the compositor event during
its draw call. After checking pending input the message pump checks for
an already offered tick before waiting. A second unclaimed tick during
drawing can still transfer to the queue. Multiple windows continue to
use the queue. There are no synthetic ticks or threshold changes.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and two late callbacks.
Queue and event each recorded one.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.31 adaptive | 2880 | 12 | 12 | 15.861 | 12 | 0 |
| 0.3.32 adaptive | 2879 | 8 | 8 | 14.071 | 5 | 0 |
| 0.3.32 queue | 2876 | 11 | 11 | 24.137 | 11 | 1 |
| 0.3.32 event | 2879 | 7 | 7 | 17.502 | 6 | 0 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 117 | 13.867 | 117.860 | 13.801 | 13.813 |
| 1 | 186 | 13.240 | 103.990 | 13.170 | 13.183 |
| 1 | 329 | 13.837 | 108.673 | 12.179 | 12.187 |
| 1 | 685 | 13.302 | 106.140 | 13.273 | 13.283 |
| 1 | 899 | 14.071 | 109.112 | 8.387 | 8.396 |
| 2 | 1129 | 12.641 | 105.087 | 12.591 | 12.601 |
| 2 | 1200 | 13.564 | 104.064 | 8.222 | 8.226 |
| 2 | 1414 | 13.418 | 105.930 | 13.354 | 13.377 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 481 | 6.945 | 5.362 | 21.836 | 1 |
| 685 | 0.919 | 9.744 | 11.662 | 1 |
| 756 | 7.101 | 5.094 | 7.176 | 1 |
| 899 | 4.021 | 3.411 | 10.017 | 1 |
| 1326 | 0.738 | 11.619 | 12.913 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship332-event1.marked | 52 / 58 | 8.337 | 8.667 |
| ship332-event1.native | 24 / 32 | 8.332 | 8.967 |
| ship332-event2.native | 53 / 71 | 8.335 | 8.363 |
| ship332-new1.marked | 24 / 20 | 8.331 | 9.458 |
| ship332-new1.native | 20 / 29 | 8.355 | 11.701 |
| ship332-new2.native | 68 / 74 | 8.334 | 9.674 |
| ship332-old1.marked | 56 / 76 | 8.317 | 9.570 |
| ship332-old1.native | 80 / 19 | 8.321 | 8.507 |
| ship332-old2.native | 63 / 48 | 8.334 | 8.397 |
| ship332-queue1.marked | 62 / 23 | 8.322 | 8.903 |
| ship332-queue1.native | 41 / 45 | 8.335 | 8.390 |
| ship332-queue2.native | 29 / 51 | 8.333 | 10.793 |

## Event delivery

| Pass | Early claim checks | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship332-event1.marked | 3 | 0 | 1 |
| ship332-event1.native | 4 | 0 | 1 |
| ship332-event2.native | 3 | 0 | 1 |
| ship332-new1.marked | 1 | 0 | 0 |
| ship332-new1.native | 1 | 2 | 0 |
| ship332-new2.native | 1 | 1 | 0 |
| ship332-old1.marked | 0 | 2 | 0 |
| ship332-old1.native | 0 | 1 | 0 |
| ship332-old2.native | 0 | 1 | 0 |
| ship332-queue1.marked | 0 | 1 | 0 |
| ship332-queue1.native | 0 | 3 | 0 |
| ship332-queue2.native | 0 | 1 | 0 |

## Interpretation

Five of the eight late adaptive callbacks were already over budget at
first wake. All eight ended in the 100–120 ms scheduler band. Each adaptive
native pass saw just one early claim check including warm-up. The new
path alone cannot explain the difference between the two builds.
Both builds produced more gaps than in the previous session. The five
new unseen IDs reached paint, and each next output reported one update.
The test restored both 4K displays to 60 Hz.

Replay the archived measurements with `python -X utf8 scripts/work-sets-timing.py`.
