# Calendar release timing

## Previous adaptive callback delays

The limit is 12.5 ms. Times are relative to the preceding callback.
Wake is the first return from the compositor wait. Handoff is the first
event offer or message post. The difference between wake and handoff
includes device and visibility checks as well as scheduling.

| Pass | ID | Interval ms | Wake ms | Handoff ms | Remaining ms | Phase ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 204 | 14.211 | 12.470 | 12.483 | 1.728 | 107.397 |
| 1 | 774 | 14.167 | 14.079 | 14.099 | 0.068 | 107.781 |
| 1 | 845 | 15.477 | 15.044 | 15.059 | 0.418 | 106.816 |
| 1 | 917 | 14.249 | 8.308 | 8.319 | 5.930 | 111.841 |
| 1 | 1130 | 13.864 | 13.823 | 13.838 | 0.026 | 105.287 |
| 2 | 121 | 14.565 | 12.327 | 12.340 | 2.225 | 107.533 |
| 2 | 193 | 12.881 | 10.149 | 10.161 | 2.720 | 112.120 |
| 2 | 335 | 13.963 | 13.764 | 13.780 | 0.183 | 109.018 |
| 2 | 477 | 14.295 | 9.965 | 9.970 | 4.325 | 105.245 |
| 2 | 905 | 13.063 | 9.666 | 9.675 | 3.388 | 108.371 |
| 2 | 976 | 14.623 | 12.887 | 12.902 | 1.721 | 107.869 |
| 2 | 1047 | 14.732 | 14.429 | 14.443 | 0.288 | 105.882 |
| 2 | 1261 | 17.621 | 15.354 | 15.372 | 2.249 | 110.953 |

Seven callbacks had already missed the deadline on wake.
Another 0 crossed it between wake and handoff.
The remaining 6 crossed it after the first handoff attempt.
The peak of 17.621 ms included 15.354 ms before the first wake.
All thirteen ended in the same 20 ms band of a 593.75 ms period.

## Previous marked output pass

Every absent ID has a paint timestamp. The last column reports the first
later observed ID, so consecutive gaps can share a successor. Output gap
measures the time between the surrounding Desktop Duplication samples.
Phase is measured at paint. These are separate runs from the table above.

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates | Next ID |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 55 | 562.007 | 0.702 | 8.345 | 15.434 | 2 | 56 |
| 71 | 109.479 | 1.129 | 1.231 | 8.134 | 1 | 72 |
| 253 | 430.683 | 0.495 | 8.310 | 17.073 | 2 | 254 |
| 427 | 105.551 | 5.113 | 4.346 | 2.098 | 1 | 428 |
| 433 | 149.885 | 0.919 | 8.396 | 16.826 | 2 | 434 |
| 498 | 102.951 | 6.045 | 9.398 | 7.357 | 1 | 499 |
| 558 | 4.720 | 1.539 | 8.640 | 14.639 | 2 | 559 |
| 570 | 111.906 | 1.926 | 2.112 | 9.183 | 1 | 571 |
| 783 | 98.618 | 1.615 | 12.776 | 9.928 | 2 | 784 |
| 842 | 590.043 | 1.345 | 9.625 | 18.931 | 2 | 843 |
| 845 | 21.763 | 1.823 | 9.457 | 13.781 | 2 | 846 |
| 855 | 110.900 | 2.956 | 3.096 | 17.853 | 2 | 857 |
| 856 | 113.996 | 2.047 | 8.077 | 17.853 | 2 | 857 |
| 926 | 110.499 | 1.984 | 2.272 | 15.089 | 1 | 927 |
| 943 | 245.164 | 1.748 | 8.564 | 12.293 | 2 | 944 |
| 1100 | 365.046 | 1.275 | 8.341 | 15.768 | 2 | 1101 |
| 1139 | 96.733 | 1.287 | 10.980 | 8.737 | 1 | 1140 |
| 1145 | 146.483 | 1.428 | 7.962 | 14.972 | 2 | 1146 |
| 1185 | 479.575 | 1.071 | 8.421 | 5.609 | 1 | 1186 |
| 1206 | 60.453 | 0.829 | 8.715 | 16.232 | 2 | 1207 |
| 1211 | 106.896 | 3.866 | 7.027 | 5.825 | 1 | 1212 |
| 1317 | 400.525 | 1.284 | 8.296 | 17.339 | 2 | 1318 |
| 1347 | 57.196 | 1.569 | 8.696 | 17.009 | 2 | 1348 |
| 1349 | 73.843 | 1.637 | 7.875 | 16.418 | 2 | 1350 |
| 1352 | 98.830 | 1.640 | 11.873 | 14.117 | 2 | 1353 |
| 1379 | 324.086 | 1.552 | 8.332 | 16.482 | 2 | 1380 |

Eighteen absent IDs had a successor with two accumulated updates.
The other eight had one. IDs 855 and 856 shared a gap. IDs 71, 570 and 926
were followed by another paint within 2.3 ms. ID 498 took 6.045 ms to
reach paint. These observations cannot establish physical scanout.

## Clock change

The compositor worker requests HighQoS after sustained short waits and
returns control to Windows after sustained slow or failed waits. The
request applies only to the dedicated clock thread. The code keeps the
native compositor wait, one pending callback and the same timing threshold.
It does not add synthetic callbacks or change system power settings.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue recorded one late interval and event recorded zero.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.29 adaptive | 2877 | 16 | 16 | 19.279 | 8 | 1 |
| 0.3.30 adaptive | 2878 | 15 | 15 | 17.148 | 8 | 2 |
| 0.3.30 queue | 2874 | 18 | 18 | 19.684 | 7 | 1 |
| 0.3.30 event | 2879 | 14 | 14 | 16.780 | 7 | 0 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 129 | 13.671 | 108.290 | 11.703 | 11.713 |
| 1 | 485 | 13.349 | 106.108 | 13.293 | 13.314 |
| 1 | 699 | 14.075 | 108.888 | 13.426 | 13.445 |
| 1 | 770 | 13.789 | 106.553 | 8.991 | 9.003 |
| 1 | 841 | 17.052 | 107.754 | 8.267 | 8.276 |
| 1 | 1054 | 14.435 | 107.262 | 14.369 | 14.383 |
| 1 | 1268 | 14.625 | 109.589 | 11.634 | 11.645 |
| 2 | 405 | 14.681 | 109.041 | 10.514 | 10.529 |
| 2 | 690 | 16.005 | 110.595 | 12.346 | 12.451 |
| 2 | 761 | 13.839 | 106.386 | 10.017 | 10.023 |
| 2 | 904 | 13.667 | 110.368 | 8.777 | 8.783 |
| 2 | 1189 | 13.447 | 110.165 | 13.384 | 13.407 |
| 2 | 1260 | 17.148 | 111.924 | 14.760 | 14.778 |
| 2 | 1330 | 16.058 | 108.679 | 12.019 | 12.027 |
| 2 | 1401 | 13.712 | 104.276 | 11.658 | 11.664 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 323 | 2.220 | 6.567 | 8.241 | 1 |
| 536 | 11.361 | 2.200 | 12.610 | 1 |
| 750 | 3.669 | 2.219 | 2.763 | 1 |
| 941 | 1.570 | 8.118 | 16.573 | 2 |
| 964 | 6.734 | 2.330 | 11.204 | 1 |
| 1107 | 1.326 | 1.348 | 9.192 | 1 |
| 1177 | 1.340 | 8.098 | 14.619 | 2 |
| 1249 | 0.907 | 2.257 | 15.882 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship330-event1.marked | 71 / 8 | 8.332 | 8.814 |
| ship330-event1.native | 34 / 60 | 8.331 | 8.463 |
| ship330-event2.native | 45 / 20 | 8.348 | 8.494 |
| ship330-new1.marked | 28 / 40 | 8.334 | 8.468 |
| ship330-new1.native | 37 / 60 | 8.328 | 13.349 |
| ship330-new2.native | 27 / 57 | 8.340 | 9.111 |
| ship330-old1.marked | 33 / 25 | 8.327 | 10.227 |
| ship330-old1.native | 94 / 29 | 8.334 | 9.341 |
| ship330-old2.native | 53 / 62 | 8.334 | 9.374 |
| ship330-queue1.marked | 42 / 35 | 8.324 | 8.600 |
| ship330-queue1.native | 48 / 37 | 8.326 | 11.259 |
| ship330-queue2.native | 65 / 26 | 8.334 | 12.747 |

## Interpretation

Five of the fifteen late adaptive callbacks were over budget on wake.
The other ten crossed the threshold after the first handoff attempt.
ID 485 in the first native pass fell inside the wide Island transition,
with 13.293 ms already elapsed before wake. All fifteen were in the same
scheduler band. Both adaptive builds had eight unseen markers in this
session. The older session had 26. The comparison cannot attribute that
difference to the new worker hint or prove that any marker reached scanout.
Both displays were verified at 3840 × 2160 and 60 Hz after testing.

Replay the archived measurements with `python -X utf8 scripts/calendar-timing.py`.
