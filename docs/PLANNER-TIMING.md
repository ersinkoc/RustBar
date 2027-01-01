# Daily Planner timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 197 | 13.395 | 106.422 | 13.309 | 13.323 | 13.357 | 1.426 |
| 1 | 268 | 14.551 | 105.531 | 14.463 | 14.481 | 14.512 | 1.357 |
| 1 | 411 | 13.432 | 108.681 | 10.940 | 10.956 | 13.380 | 1.406 |
| 1 | 482 | 19.138 | 112.266 | 10.239 | 10.253 | 19.115 | 16.070 |
| 1 | 552 | 13.713 | 104.723 | 13.009 | 13.653 | 13.679 | 0.964 |
| 1 | 766 | 13.509 | 106.651 | 13.454 | 13.471 | 13.486 | 1.633 |
| 2 | 785 | 15.700 | 106.425 | 15.617 | 15.651 | 15.673 | 1.680 |
| 2 | 1426 | 13.858 | 110.965 | 9.350 | 10.948 | 13.841 | 0.925 |

Five callbacks (197, 268, 552, 766 and 785) crossed the 12.5 ms limit by
first wake. For 411 and 1426 UI receipt followed signal completion by
2.421 and 2.893 ms. At 482 the previous wide Island draw returned at
16.070 ms. The signal at 10.253 ms was followed by another wake at
17.287 ms. The fallback reached dequeue at 19.115 ms. These are elapsed
times including scheduling and not an attribution to a particular driver.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 93 | 101.305 | 0.635 | 10.017 | 6.779 | 1 |
| 236 | 106.781 | 0.454 | 6.605 | 3.562 | 1 |
| 448 | 98.872 | 0.430 | 10.699 | 11.415 | 1 |
| 518 | 89.671 | 1.570 | 9.737 | 8.028 | 1 |
| 520 | 110.034 | 3.335 | 4.284 | 4.559 | 1 |
| 591 | 108.958 | 1.297 | 3.240 | 4.439 | 1 |
| 733 | 109.010 | 10.366 | 2.626 | 6.868 | 1 |
| 1301 | 101.918 | 3.141 | 6.627 | 3.693 | 1 |
| 1373 | 111.525 | 1.861 | 2.668 | 3.701 | 1 |

All nine reached paint. Seven reached paint within the scheduler band.
ID 448 had the largest gap between surrounding output samples at 11.415 ms.
ID 733 took 10.366 ms to reach paint. The next paint followed after
2.626 ms. Each successor reported one accumulated update. The reader
cannot establish physical scanout.

## Island opening

When motion is enabled the wide Live deck shows controls first and
adds one landscape per frame over the next three callbacks. The first
12 intervals are retained to include these uploads. The native signal
source and the 12.5 ms measurement threshold remain unchanged.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and two late callbacks.
Queue recorded five late intervals in 720. Event recorded two in 719.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.34 adaptive | 2868 | 24 | 23 | 21.554 | 10 | 2 |
| 0.3.35 adaptive | 2876 | 26 | 25 | 19.600 | 9 | 0 |
| 0.3.35 queue | 2873 | 25 | 25 | 22.406 | 7 | 1 |
| 0.3.35 event | 2874 | 25 | 23 | 20.794 | 12 | 0 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 5 | 15.207 | 112.118 | 15.166 | 15.175 |
| 1 | 76 | 17.616 | 112.522 | 17.559 | 17.572 |
| 1 | 147 | 14.331 | 107.191 | 14.251 | 14.267 |
| 1 | 361 | 14.689 | 109.706 | 14.654 | 14.661 |
| 1 | 503 | 16.502 | 107.350 | 16.430 | 16.443 |
| 1 | 788 | 15.843 | 106.773 | 15.800 | 15.807 |
| 1 | 860 | 15.297 | 112.509 | 15.255 | 15.267 |
| 1 | 931 | 13.696 | 108.841 | 13.635 | 13.644 |
| 1 | 1073 | 15.420 | 106.487 | 15.381 | 15.387 |
| 1 | 1134 | 13.020 | 18.772 | 8.194 | 8.200 |
| 1 | 1358 | 13.763 | 104.886 | 13.721 | 13.726 |
| 2 | 86 | 14.143 | 106.479 | 13.106 | 13.121 |
| 2 | 157 | 19.600 | 109.812 | 19.515 | 19.527 |
| 2 | 228 | 15.357 | 111.844 | 15.231 | 15.238 |
| 2 | 300 | 14.031 | 117.634 | 13.980 | 13.986 |
| 2 | 370 | 13.590 | 105.995 | 13.520 | 13.529 |
| 2 | 441 | 14.771 | 105.115 | 14.648 | 14.654 |
| 2 | 584 | 16.224 | 110.706 | 10.761 | 10.773 |
| 2 | 726 | 13.656 | 104.063 | 13.304 | 13.308 |
| 2 | 798 | 13.541 | 110.237 | 13.464 | 13.473 |
| 2 | 869 | 12.994 | 107.612 | 12.915 | 12.925 |
| 2 | 940 | 14.823 | 107.406 | 14.429 | 14.434 |
| 2 | 1011 | 13.836 | 104.369 | 13.780 | 13.789 |
| 2 | 1082 | 16.173 | 112.957 | 16.142 | 16.146 |
| 2 | 1153 | 17.635 | 112.319 | 17.562 | 17.573 |
| 2 | 1294 | 17.548 | 108.117 | 17.449 | 17.482 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 74 | 1.010 | 1.878 | 4.531 | 1 |
| 499 | 9.692 | 6.574 | 12.807 | 1 |
| 571 | 1.439 | 2.475 | 5.657 | 1 |
| 643 | 1.187 | 2.448 | 6.069 | 1 |
| 666 | 1.400 | 8.352 | 5.281 | 1 |
| 1070 | 2.894 | 5.348 | 2.466 | 1 |
| 1140 | 2.020 | 10.364 | 7.279 | 1 |
| 1283 | 0.766 | 10.832 | 13.081 | 1 |
| 1426 | 0.717 | 7.418 | 2.947 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship335-event1.marked | 57 / 73 | 8.336 | 10.366 |
| ship335-event1.native | 88 / 63 | 8.331 | 9.227 |
| ship335-event2.native | 66 / 81 | 8.329 | 11.056 |
| ship335-new1.marked | 68 / 65 | 8.329 | 9.508 |
| ship335-new1.native | 71 / 66 | 8.344 | 9.371 |
| ship335-new2.native | 77 / 70 | 8.331 | 8.492 |
| ship335-old1.marked | 54 / 53 | 8.298 | 18.061 |
| ship335-old1.native | 74 / 59 | 8.361 | 10.341 |
| ship335-old2.native | 57 / 49 | 8.333 | 8.492 |
| ship335-queue1.marked | 54 / 52 | 8.336 | 18.444 |
| ship335-queue1.native | 63 / 77 | 8.327 | 8.764 |
| ship335-queue2.native | 71 / 62 | 8.331 | 8.556 |

## Event delivery

| Pass | Worker registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship335-event1.marked | 1 | 0 | 1 |
| ship335-event1.native | 1 | 0 | 1 |
| ship335-event2.native | 1 | 0 | 1 |
| ship335-new1.marked | 1 | 2 | 1 |
| ship335-new1.native | 1 | 1 | 0 |
| ship335-new2.native | 1 | 2 | 0 |
| ship335-old1.marked | 1 | 1 | 0 |
| ship335-old1.native | 1 | 1 | 0 |
| ship335-old2.native | 1 | 1 | 0 |
| ship335-queue1.marked | 1 | 2 | 0 |
| ship335-queue1.native | 1 | 2 | 0 |
| ship335-queue2.native | 1 | 2 | 0 |

## Interpretation

The first twelve wide Island intervals stayed below 12.5 ms in both
adaptive passes. Peaks were 9.371 and 8.492 ms. The corresponding
baseline peaks were 10.341 and 8.492 ms. The prior 19.138 ms opening
stall did not recur on either build, so this is not a causal result.

Across the full adaptive passes 24 of 26 late callbacks were over budget
by first wake. The baseline had 23 of 24. The 19.600 ms maximum in pass
two included 19.515 ms before the clock woke. All nine missing markers
reached paint. Seven fell within the scheduler band. ID 499 took 9.692 ms
to reach paint. IDs 74, 571 and 643 were followed by a paint within 2.5 ms.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/planner-timing.py`.
