# Daily collection timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 64 | 20.826 | 114.672 | 14.381 | 14.427 | 20.786 | 0.714 |
| 1 | 134 | 19.743 | 111.574 | 13.298 | 16.372 | 19.704 | 0.952 |
| 1 | 490 | 13.185 | 111.321 | 12.003 | 12.018 | 13.174 | 13.017 |
| 1 | 632 | 14.990 | 109.016 | 14.925 | 14.943 | 14.961 | 1.641 |
| 1 | 703 | 17.230 | 109.247 | 15.374 | — | 17.207 | 1.282 |
| 1 | 987 | 13.279 | 105.453 | 12.727 | 13.197 | 13.234 | 2.199 |
| 1 | 1201 | 18.318 | 112.649 | 12.971 | 15.796 | 18.271 | 2.333 |
| 1 | 1271 | 13.957 | 106.281 | 13.876 | 13.898 | 13.920 | 2.324 |
| 1 | 1342 | 14.343 | 104.512 | 8.284 | — | 14.311 | 1.996 |
| 1 | 1413 | 14.532 | 111.003 | 14.459 | 14.473 | 14.498 | 1.924 |
| 2 | 90 | 14.557 | 110.719 | 11.165 | 11.190 | 14.518 | 1.262 |
| 2 | 161 | 12.672 | 106.815 | 12.603 | 12.628 | 12.644 | 1.453 |
| 2 | 232 | 14.352 | 106.509 | 11.870 | — | 14.320 | 1.364 |
| 2 | 375 | 14.016 | 110.284 | 9.039 | 11.035 | 13.970 | 1.213 |
| 2 | 446 | 14.822 | 109.044 | 14.762 | 14.789 | 14.799 | 1.070 |
| 2 | 517 | 16.923 | 109.044 | 8.272 | 8.282 | 16.886 | 2.360 |
| 2 | 659 | 14.561 | 110.890 | 12.227 | — | 14.544 | 1.825 |
| 2 | 872 | 14.613 | 113.138 | 8.520 | 8.534 | 14.602 | 14.488 |
| 2 | 1014 | 12.845 | 107.181 | 12.768 | 12.809 | 12.824 | 1.538 |
| 2 | 1157 | 14.210 | 112.848 | 11.472 | 11.482 | 14.195 | 13.945 |
| 2 | 1228 | 19.274 | 115.844 | 10.569 | 10.578 | 19.252 | 1.322 |
| 2 | 1298 | 15.929 | 110.408 | 8.242 | 12.753 | 15.904 | 1.768 |

All 22 callbacks ended within the recurring 100–120 ms band of a
593.75 ms period. Eleven already exceeded the limit on first wake.
IDs 490, 872 and 1157 also had previous draw return times above
12.5 ms. At IDs 64, 517 and 1228 a second wake merged before event
receipt. The worker woke at 8.272 ms at ID 517 and the UI received
the signal at 16.886 ms. A dash means no completion stamp was
captured before the callback.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 115 | 108.763 | 0.788 | 7.574 | 5.101 | 1 |
| 245 | 10.057 | 0.686 | 8.491 | 4.531 | 1 |
| 327 | 99.659 | 0.437 | 12.935 | 12.332 | 1 |
| 398 | 97.583 | 0.624 | 11.912 | 3.096 | 1 |
| 475 | 145.970 | 0.676 | 8.065 | 14.740 | 2 |
| 480 | 193.064 | 6.496 | 5.263 | 19.569 | 1 |
| 489 | 264.886 | 2.976 | 7.843 | 8.141 | 1 |
| 577 | 411.233 | 1.639 | 8.706 | 4.980 | 1 |
| 591 | 527.960 | 1.710 | 9.305 | 5.322 | 1 |
| 607 | 68.472 | 2.493 | 8.652 | 9.768 | 1 |
| 611 | 101.117 | 2.004 | 12.368 | 6.268 | 1 |
| 625 | 217.616 | 1.785 | 8.587 | 7.386 | 1 |
| 639 | 334.659 | 2.222 | 8.234 | 10.519 | 1 |
| 683 | 112.347 | 3.765 | 3.932 | 8.451 | 1 |
| 727 | 475.561 | 3.443 | 7.798 | 7.622 | 1 |
| 756 | 122.183 | 2.233 | 8.125 | 8.339 | 1 |
| 842 | 246.119 | 3.089 | 7.423 | 9.223 | 1 |
| 849 | 304.771 | 3.351 | 7.163 | 6.478 | 1 |
| 851 | 325.795 | 2.603 | 2.075 | 9.362 | 1 |
| 896 | 108.778 | 6.499 | 4.096 | 8.116 | 1 |
| 903 | 160.411 | 2.801 | 6.860 | 6.650 | 1 |
| 939 | 459.984 | 2.341 | 8.286 | 6.348 | 1 |
| 967 | 98.142 | 0.999 | 10.008 | 12.486 | 1 |
| 971 | 132.010 | 1.413 | 8.224 | 8.772 | 1 |
| 1090 | 538.712 | 1.831 | 8.657 | 7.540 | 1 |
| 1109 | 106.016 | 1.448 | 6.424 | 7.816 | 1 |
| 1146 | 411.399 | 1.589 | 8.274 | 10.016 | 1 |
| 1185 | 142.869 | 1.789 | 7.679 | 8.947 | 1 |
| 1198 | 255.562 | 6.177 | 3.578 | 23.062 | 1 |
| 1210 | 350.818 | 1.454 | 8.987 | 8.758 | 1 |
| 1251 | 99.869 | 2.423 | 8.822 | 7.915 | 1 |
| 1402 | 169.026 | 0.874 | 8.555 | 6.006 | 1 |
| 1405 | 194.961 | 1.842 | 8.253 | 9.838 | 1 |

All 33 IDs reached paint. Five paint stamps fell in the recurring
band. IDs 480, 896 and 1198 took over 6 ms to reach paint. The gap
around 1198 lasted 23.062 ms. Only the successor to 475 reported two
accumulated updates. These observations cannot prove physical scanout.

## Wide Island

The wide Live scene now finishes staging artwork before requesting
new DWM thumbnails. Controls remain available immediately. Clock source,
priorities and the late threshold are unchanged.

## Private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 0 | 23.990 | 16.957 |
| queue | 719 | 3 | 27.616 | 16.803 |
| event | 719 | 0 | 24.122 | 16.987 |

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.39 adaptive | 2877 | 10 | 10 | 20.670 | 12 | 2 |
| 0.3.40 adaptive | 2878 | 12 | 12 | 19.509 | 15 | 2 |
| 0.3.40 queue | 2877 | 16 | 16 | 20.026 | 13 | 1 |
| 0.3.40 event | 2877 | 10 | 10 | 21.057 | 8 | 1 |

## Final adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 105 | 13.966 | 105.708 | 12.182 | 12.198 |
| 1 | 248 | 14.195 | 109.809 | 8.806 | 14.132 |
| 1 | 320 | 13.352 | 115.265 | 12.484 | 12.495 |
| 2 | 82 | 12.680 | 107.809 | 11.590 | 11.601 |
| 2 | 153 | 15.141 | 108.211 | 13.779 | 13.791 |
| 2 | 224 | 13.012 | 103.972 | 12.983 | 12.988 |
| 2 | 509 | 12.752 | 103.805 | 10.531 | 10.537 |
| 2 | 794 | 15.469 | 106.583 | 8.323 | 8.325 |
| 2 | 1008 | 12.691 | 105.984 | 12.626 | 12.630 |
| 2 | 1079 | 12.871 | 104.090 | 12.774 | 12.791 |
| 2 | 1222 | 19.509 | 115.041 | 10.079 | 10.091 |
| 2 | 1435 | 16.893 | 114.532 | 16.822 | 16.836 |

## Final adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 133 | 0.676 | 10.217 | 3.856 | 1 |
| 205 | 0.704 | 2.579 | 4.012 | 1 |
| 333 | 0.957 | 8.056 | 4.126 | 1 |
| 347 | 0.434 | 4.638 | 3.628 | 1 |
| 419 | 0.966 | 0.983 | 10.800 | 1 |
| 481 | 6.739 | 6.393 | 18.930 | 1 |
| 490 | 1.825 | 5.072 | 7.809 | 1 |
| 561 | 1.109 | 2.627 | 5.063 | 1 |
| 632 | 2.426 | 3.535 | 6.977 | 1 |
| 703 | 1.582 | 2.511 | 4.611 | 1 |
| 774 | 2.302 | 11.432 | 5.852 | 1 |
| 845 | 1.705 | 13.970 | 23.279 | 2 |
| 1128 | 1.347 | 3.963 | 10.752 | 2 |
| 1200 | 1.448 | 7.559 | 3.628 | 1 |
| 1413 | 1.221 | 9.224 | 6.939 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship340-event1.marked | 46 / 61 | 8.335 | 8.380 |
| ship340-event1.native | 25 / 19 | 8.323 | 8.410 |
| ship340-event2.native | 29 / 42 | 8.328 | 8.377 |
| ship340-new1.marked | 62 / 73 | 8.331 | 14.024 |
| ship340-new1.native | 51 / 64 | 8.331 | 8.383 |
| ship340-new2.native | 43 / 71 | 8.319 | 8.390 |
| ship340-old1.marked | 54 / 71 | 8.327 | 12.738 |
| ship340-old1.native | 62 / 73 | 8.338 | 20.670 |
| ship340-old2.native | 51 / 48 | 8.331 | 8.367 |
| ship340-queue1.marked | 56 / 76 | 8.329 | 9.922 |
| ship340-queue1.native | 36 / 26 | 8.334 | 8.385 |
| ship340-queue2.native | 46 / 45 | 8.320 | 8.595 |

## Event delivery

| Pass | Draw offers | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship340-event1.marked | 4 | 2 | 1 |
| ship340-event1.native | 4 | 3 | 1 |
| ship340-event2.native | 2 | 1 | 1 |
| ship340-new1.marked | 3 | 4 | 0 |
| ship340-new1.native | 3 | 2 | 0 |
| ship340-new2.native | 2 | 2 | 0 |
| ship340-old1.marked | 5 | 2 | 0 |
| ship340-old1.native | 3 | 1 | 0 |
| ship340-old2.native | 3 | 2 | 0 |
| ship340-queue1.marked | 0 | 3 | 0 |
| ship340-queue1.native | 0 | 1 | 0 |
| ship340-queue2.native | 0 | 1 | 0 |

## Interpretation

The first twelve wide Island intervals peaked at 8.383 and 8.390 ms
in the two native passes. The separate marked pass peaked at 14.024 ms
during opening. The paired 0.3.39 native peaks were 20.670 and 8.367 ms.
These short runs do not establish an overall improvement.

All twelve adaptive delays ended in the recurring band. Five were late
on first wake. In pass two at ID 1222 the worker woke at 10.079 ms and
finished signaling at 10.099 ms. Another wake merged before UI receipt
at 19.459 ms. At ID 794 signaling finished at 8.329 ms and receipt
followed at 15.463 ms.

The marked pass observed 1,422 of 1,437 IDs including both endpoints.
All fifteen unseen IDs reached paint. IDs 845 and 1128 were followed by
two accumulated updates. ID 481 reached paint after 6.739 ms. These
samples do not distinguish a skipped presentation from a missed capture.
The paired baseline had fewer late callbacks and fewer missing IDs.
The earlier archive had 22 delays and 33 missing IDs under different load.

Both monitors were restored to 4K 60 Hz. Replay this report with
`python -X utf8 scripts/collection-timing.py`.
