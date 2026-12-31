# Quick Control Center timing

## Prior 120 Hz adaptive delays

Each stage is measured in milliseconds since the preceding callback.
Signal completion and event receipt can be concurrent. A missing stage
means the probe did not see it inside this interval. A merge indicates
another compositor tick arrived while one was still pending.

| Pass | ID | Interval | Wake | Signal complete | Event received | Merged | Phase |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 129 | 13.671 | 11.703 | 13.629 | 13.652 | 0 | 108.290 |
| 1 | 485 | 13.349 | 13.293 | 13.326 | 13.337 | 0 | 106.108 |
| 1 | 699 | 14.075 | 13.426 | 13.455 | 14.047 | 0 | 108.888 |
| 1 | 770 | 13.789 | 8.991 | 9.011 | 13.752 | 0 | 106.553 |
| 1 | 841 | 17.052 | 8.267 | 8.28 | 16.863 | 1 | 107.754 |
| 1 | 1054 | 14.435 | 14.369 | 14.388 | 14.402 | 0 | 107.262 |
| 1 | 1268 | 14.625 | 11.634 | 14.585 | 14.610 | 0 | 109.589 |
| 2 | 405 | 14.681 | 10.514 | 10.773 | 14.657 | 0 | 109.041 |
| 2 | 690 | 16.005 | 12.346 | 12.456 | 15.966 | 0 | 110.595 |
| 2 | 761 | 13.839 | 10.017 | 13.677 | 13.804 | 0 | 106.386 |
| 2 | 904 | 13.667 | 8.777 | — | 13.645 | 0 | 110.368 |
| 2 | 1189 | 13.447 | 13.384 | 13.415 | 13.428 | 0 | 110.165 |
| 2 | 1260 | 17.148 | 14.760 | 14.798 | 17.130 | 1 | 111.924 |
| 2 | 1330 | 16.058 | 12.019 | 12.031 | 16.033 | 0 | 108.679 |
| 2 | 1401 | 13.712 | 11.658 | 13.67 | 13.687 | 0 | 104.276 |

Five waits had exceeded the budget on wake. Four more crossed the limit
before signal completion. Five more had a completed signal by 12.5 ms but
the UI thread received it too late. For ID 904 there was no signal completion
inside the interval. IDs 841 and 1260 each merged another wake.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 323 | 107.605 | 2.220 | 6.567 | 8.241 | 1 |
| 536 | 109.671 | 11.361 | 2.200 | 12.610 | 1 |
| 750 | 109.753 | 3.669 | 2.219 | 2.763 | 1 |
| 941 | 506.316 | 1.570 | 8.118 | 16.573 | 2 |
| 964 | 111.909 | 6.734 | 2.330 | 11.204 | 1 |
| 1107 | 115.003 | 1.326 | 1.348 | 9.192 | 1 |
| 1177 | 97.829 | 1.340 | 8.098 | 14.619 | 2 |
| 1249 | 110.862 | 0.907 | 2.257 | 15.882 | 1 |

Six of eight unseen IDs were painted within the 100–120 ms band in a
593.75 ms period. Five of those six were followed by another paint within
2.34 ms. The two outside the band had a successor with two accumulated
updates. ID 536 took 11.361 ms to reach paint. Desktop Duplication cannot
establish physical scanout or distinguish every dropped frame from a missed
capture. All eight IDs reached the application paint probe.

## Scheduling change

During interactive rendering the UI thread requests HighQoS if Windows
reports system-managed throttling. The existing motion guard releases the
hint at rest. The worker, delivery algorithm and 12.5 ms limit are unchanged.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue recorded zero late intervals and event recorded three.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.30 adaptive | 2879 | 3 | 3 | 18.729 | 7 | 0 |
| 0.3.31 adaptive | 2880 | 6 | 6 | 15.131 | 3 | 0 |
| 0.3.31 queue | 2879 | 10 | 10 | 18.720 | 6 | 3 |
| 0.3.31 event | 2880 | 8 | 8 | 17.109 | 5 | 2 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 287 | 12.964 | 108.115 | 8.869 | 8.875 |
| 1 | 358 | 12.995 | 106.092 | 11.377 | 11.389 |
| 1 | 501 | 13.890 | 111.152 | 13.575 | 13.592 |
| 1 | 999 | 12.670 | 103.856 | 12.533 | 12.539 |
| 1 | 1142 | 14.455 | 110.504 | 10.400 | 10.410 |
| 2 | 131 | 15.131 | 111.847 | 14.851 | 14.860 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 503 | 3.762 | 2.625 | 9.526 | 1 |
| 870 | 1.580 | 10.657 | 17.127 | 1 |
| 1358 | 1.246 | 4.988 | 3.784 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship331-event1.marked | 23 / 44 | 8.328 | 8.424 |
| ship331-event1.native | 66 / 62 | 8.337 | 16.258 |
| ship331-event2.native | 21 / 10 | 8.330 | 8.493 |
| ship331-new1.marked | 32 / 16 | 8.329 | 8.726 |
| ship331-new1.native | 34 / 52 | 8.324 | 8.376 |
| ship331-new2.native | 19 / 16 | 8.334 | 12.247 |
| ship331-old1.marked | 22 / 16 | 8.334 | 8.388 |
| ship331-old1.native | 66 / 25 | 8.333 | 11.606 |
| ship331-old2.native | 34 / 28 | 8.339 | 8.423 |
| ship331-queue1.marked | 31 / 20 | 8.338 | 8.451 |
| ship331-queue1.native | 87 / 40 | 8.334 | 8.396 |
| ship331-queue2.native | 43 / 10 | 8.330 | 8.385 |

## Interpretation

The previous session recorded 15 late callbacks and eight unseen markers.
In this session the adaptive baseline had three late callbacks versus six
for the new build. The new peak was shorter and the separate marked pass
had three unseen IDs instead of seven. Variable load and the small sample
do not establish a causal improvement. IDs 501, 999 and 131 exceeded the
deadline by first wake. The other three crossed it after the first handoff.
Both default wide Island openings stayed below 12.5 ms over their first
twelve intervals. Both screens returned to 4K 60 Hz.

Replay the archived measurements with `python -X utf8 scripts/controls-timing.py`.
