# System Pulse timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 391 | 13.973 | 115.469 | 8.280 | 8.287 | 13.946 | 2.418 |
| 1 | 675 | 18.691 | 111.920 | 10.489 | 10.501 | 18.657 | 1.224 |
| 1 | 1244 | 19.529 | 113.181 | 9.078 | 9.091 | 19.504 | 1.223 |
| 2 | 213 | 12.516 | 107.304 | 12.464 | 12.481 | 12.495 | 0.768 |
| 2 | 284 | 13.016 | 105.745 | 12.955 | 12.966 | 12.989 | 0.458 |
| 2 | 783 | 15.583 | 110.495 | 9.378 | 9.408 | 15.555 | 1.253 |
| 2 | 854 | 13.418 | 106.387 | 10.820 | 10.839 | 13.394 | 3.167 |
| 2 | 1139 | 16.251 | 109.299 | 14.120 | 16.176 | 16.209 | 1.745 |
| 2 | 1423 | 14.623 | 107.732 | 8.584 | 8.599 | 14.605 | 1.281 |

IDs 284 and 1139 exceeded the threshold by first wake. IDs 675 and
1244 took 8.155 and 10.412 ms from signal completion to event receipt.
Both retained a pending event across another wake. ID 213 reached dequeue
at 12.495 ms but exceeded the limit by the callback. These timings include
scheduling and cannot establish a single driver cause.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 14 | 103.153 | 2.588 | 6.406 | 5.051 | 1 |
| 155 | 96.938 | 0.514 | 12.179 | 5.039 | 1 |
| 368 | 90.749 | 0.448 | 8.233 | 16.972 | 1 |
| 426 | 574.346 | 0.666 | 8.461 | 5.142 | 1 |
| 440 | 97.409 | 0.805 | 10.734 | 5.016 | 1 |
| 512 | 106.848 | 2.220 | 6.939 | 6.349 | 1 |
| 583 | 107.299 | 1.186 | 3.401 | 4.680 | 1 |
| 654 | 105.567 | 6.856 | 3.498 | 6.686 | 1 |
| 725 | 98.667 | 2.022 | 12.470 | 8.556 | 1 |

All nine reached paint. IDs 14, 512, 583 and 654 reached paint inside
the scheduler band. ID 368 had the longest gap between surrounding
captures at 16.972 ms. IDs 583 and 654 were followed by another paint
within 3.5 ms. Each successor reported one accumulated update. This
does not establish physical scanout.

## Scheduling change

The UI thread requests the Windows Playback profile after sustained
rapid dock motion. It releases the registration at rest. The worker
keeps its existing profile. The 12.5 ms threshold is unchanged.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue and event each recorded one late interval.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.33 adaptive | 2878 | 10 | 10 | 17.560 | 12 | 1 |
| 0.3.34 adaptive | 2878 | 8 | 8 | 19.138 | 9 | 0 |
| 0.3.34 queue | 2876 | 17 | 16 | 18.697 | 11 | 1 |
| 0.3.34 event | 2879 | 12 | 12 | 16.518 | 8 | 1 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 197 | 13.395 | 106.422 | 13.309 | 13.316 |
| 1 | 268 | 14.551 | 105.531 | 14.463 | 14.470 |
| 1 | 411 | 13.432 | 108.681 | 10.940 | 10.948 |
| 1 | 482 | 19.138 | 112.266 | 10.239 | 10.250 |
| 1 | 552 | 13.713 | 104.723 | 13.009 | 13.015 |
| 1 | 766 | 13.509 | 106.651 | 13.454 | 13.465 |
| 2 | 785 | 15.700 | 106.425 | 15.617 | 15.630 |
| 2 | 1426 | 13.858 | 110.965 | 9.350 | 9.356 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 93 | 0.635 | 10.017 | 6.779 | 1 |
| 236 | 0.454 | 6.605 | 3.562 | 1 |
| 448 | 0.430 | 10.699 | 11.415 | 1 |
| 518 | 1.570 | 9.737 | 8.028 | 1 |
| 520 | 3.335 | 4.284 | 4.559 | 1 |
| 591 | 1.297 | 3.240 | 4.439 | 1 |
| 733 | 10.366 | 2.626 | 6.868 | 1 |
| 1301 | 3.141 | 6.627 | 3.693 | 1 |
| 1373 | 1.861 | 2.668 | 3.701 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship334-event1.marked | 65 / 79 | 8.335 | 8.721 |
| ship334-event1.native | 79 / 38 | 8.335 | 8.516 |
| ship334-event2.native | 97 / 39 | 8.331 | 8.583 |
| ship334-new1.marked | 65 / 57 | 8.348 | 11.461 |
| ship334-new1.native | 99 / 51 | 8.334 | 19.138 |
| ship334-new2.native | 38 / 18 | 8.345 | 8.380 |
| ship334-old1.marked | 52 / 60 | 8.339 | 8.412 |
| ship334-old1.native | 66 / 83 | 8.333 | 8.422 |
| ship334-old2.native | 28 / 56 | 8.328 | 8.575 |
| ship334-queue1.marked | 70 / 62 | 8.332 | 8.414 |
| ship334-queue1.native | 39 / 90 | 8.339 | 8.710 |
| ship334-queue2.native | 77 / 97 | 8.335 | 12.371 |

## Event delivery

| Pass | Worker registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship334-event1.marked | 1 | 0 | 1 |
| ship334-event1.native | 1 | 0 | 1 |
| ship334-event2.native | 1 | 2 | 1 |
| ship334-new1.marked | 1 | 3 | 0 |
| ship334-new1.native | 1 | 2 | 1 |
| ship334-new2.native | 1 | 2 | 0 |
| ship334-old1.marked | 1 | 2 | 0 |
| ship334-old1.native | 1 | 1 | 0 |
| ship334-old2.native | 1 | 2 | 0 |
| ship334-queue1.marked | 1 | 1 | 0 |
| ship334-queue1.native | 1 | 2 | 0 |
| ship334-queue2.native | 1 | 2 | 0 |

## Interpretation

All eight late adaptive callbacks ended in the scheduler band. Five
were over budget by first wake. The peak at 482 in pass one followed
the first wide Island request. Signal completion at 10.253 ms overlapped
drawing, which returned at 16.070 ms. The queue fallback posted at
17.294 ms and was dequeued at 19.115 ms. The second pass peaked at
8.380 ms over the same opening sequence. Nine IDs were unseen in the
marked pass. All reached paint. A single update followed each one.
Registration counts in the table are for the clock worker only.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/pulse-timing.py`.
