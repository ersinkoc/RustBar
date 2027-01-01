# World Time timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5 | 15.207 | 112.118 | 15.166 | 15.181 | 15.190 | 0.589 |
| 1 | 76 | 17.616 | 112.522 | 17.559 | 17.580 | 17.595 | 0.933 |
| 1 | 147 | 14.331 | 107.191 | 14.251 | 14.273 | 14.297 | 1.035 |
| 1 | 361 | 14.689 | 109.706 | 14.654 | 14.665 | 14.676 | 0.506 |
| 1 | 503 | 16.502 | 107.350 | 16.430 | 16.450 | 16.472 | 2.230 |
| 1 | 788 | 15.843 | 106.773 | 15.800 | 15.813 | 15.829 | 1.214 |
| 1 | 860 | 15.297 | 112.509 | 15.255 | 15.272 | 15.283 | 1.599 |
| 1 | 931 | 13.696 | 108.841 | 13.635 | 13.652 | 13.665 | 1.966 |
| 1 | 1073 | 15.420 | 106.487 | 15.381 | 15.392 | 15.403 | 1.380 |
| 1 | 1134 | 13.020 | 18.772 | 8.194 | 8.203 | 13.002 | 1.614 |
| 1 | 1358 | 13.763 | 104.886 | 13.721 | 13.728 | 13.742 | 1.765 |
| 2 | 86 | 14.143 | 106.479 | 13.106 | 14.103 | 14.120 | 1.036 |
| 2 | 157 | 19.600 | 109.812 | 19.515 | 19.537 | 19.574 | 0.959 |
| 2 | 228 | 15.357 | 111.844 | 15.231 | 15.244 | 15.328 | 0.761 |
| 2 | 300 | 14.031 | 117.634 | 13.980 | 13.992 | 14.006 | 0.917 |
| 2 | 370 | 13.590 | 105.995 | 13.520 | 13.534 | 13.569 | 0.969 |
| 2 | 441 | 14.771 | 105.115 | 14.648 | 14.735 | 14.752 | 1.340 |
| 2 | 584 | 16.224 | 110.706 | 10.761 | 12.595 | 16.181 | 1.340 |
| 2 | 726 | 13.656 | 104.063 | 13.304 | 13.615 | 13.629 | 2.183 |
| 2 | 798 | 13.541 | 110.237 | 13.464 | 13.480 | 13.503 | 1.771 |
| 2 | 869 | 12.994 | 107.612 | 12.915 | 12.930 | 12.961 | 2.782 |
| 2 | 940 | 14.823 | 107.406 | 14.429 | 14.771 | 14.796 | 1.437 |
| 2 | 1011 | 13.836 | 104.369 | 13.780 | 13.798 | 13.815 | 1.802 |
| 2 | 1082 | 16.173 | 112.957 | 16.142 | 16.151 | 16.162 | 1.771 |
| 2 | 1153 | 17.635 | 112.319 | 17.562 | 17.576 | 17.597 | 1.094 |
| 2 | 1294 | 17.548 | 108.117 | 17.449 | 17.489 | 17.516 | 1.119 |

Of 26 delays, 25 ended within the 100–120 ms band of a 593.75 ms
period. In 24 cases the first wake was already over budget. At 157 the
worker woke after 19.515 ms of a 19.600 ms interval. At 1134 the event
was received 4.799 ms after signaling. At 584 the signal completed at
12.595 ms and receipt followed at 16.179 ms. The timestamps include
scheduling and cannot isolate a particular driver.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 74 | 117.655 | 1.010 | 1.878 | 4.531 | 1 |
| 499 | 107.921 | 9.692 | 6.574 | 12.807 | 1 |
| 571 | 112.859 | 1.439 | 2.475 | 5.657 | 1 |
| 643 | 118.013 | 1.187 | 2.448 | 6.069 | 1 |
| 666 | 303.846 | 1.400 | 8.352 | 5.281 | 1 |
| 1070 | 111.290 | 2.894 | 5.348 | 2.466 | 1 |
| 1140 | 98.446 | 2.020 | 10.364 | 7.279 | 1 |
| 1283 | 102.174 | 0.766 | 10.832 | 13.081 | 1 |
| 1426 | 107.122 | 0.717 | 7.418 | 2.947 | 1 |

All nine reached paint. Seven reached paint within the scheduler band.
ID 499 took 9.692 ms to reach paint. IDs 74, 571 and 643 were followed
by another paint within 2.5 ms. Each successor reported one accumulated
update. This does not establish physical scanout.

## Clock worker

During sustained high refresh the dedicated compositor clock worker
requests high priority relative to its Playback task. The UI policy,
clock source, and 12.5 ms measurement threshold remain unchanged.
The high priority column counts successful requests.

## 60 Hz control on a private desktop

The 60 Hz runs do not establish the effect of the fast-display policy.
Pass 1 preceded a date-line label adjustment. Pass 2 used the final candidate.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive / 1 | 719 | 2 | 26.938 | 17.077 |
| queue / 1 | 719 | 4 | 26.879 | 17.311 |
| event / 1 | 719 | 1 | 27.074 | 17.101 |
| adaptive / 2 | 719 | 1 | 26.134 | 17.122 |
| queue / 2 | 719 | 2 | 25.940 | 17.225 |
| event / 2 | 719 | 5 | 29.178 | 17.131 |

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.35 adaptive | 2870 | 26 | 21 | 24.134 | 15 | 0 |
| 0.3.36 adaptive | 2871 | 24 | 21 | 24.571 | 22 | 6 |
| 0.3.36 queue | 2874 | 21 | 21 | 20.248 | 35 | 14 |
| 0.3.36 event | 2876 | 18 | 17 | 20.845 | 21 | 0 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 4 | 13.557 | 112.147 | 13.467 | 13.490 |
| 1 | 75 | 19.370 | 115.895 | 11.203 | 11.222 |
| 1 | 145 | 24.571 | 119.064 | 12.012 | 12.023 |
| 1 | 215 | 14.001 | 106.400 | 13.825 | 13.849 |
| 1 | 429 | 17.349 | 111.892 | 8.488 | 8.501 |
| 1 | 479 | 14.935 | 534.542 | 8.202 | 8.217 |
| 1 | 784 | 14.482 | 107.071 | 11.879 | 11.890 |
| 1 | 1069 | 15.711 | 108.415 | 15.617 | 15.625 |
| 1 | 1283 | 13.964 | 108.872 | 13.862 | 13.875 |
| 1 | 1354 | 15.593 | 108.586 | 11.893 | 11.910 |
| 1 | 1411 | 12.607 | 580.411 | 8.240 | 8.252 |
| 1 | 1425 | 18.428 | 109.175 | 8.193 | 8.200 |
| 2 | 3 | 13.071 | 104.930 | 12.018 | 12.023 |
| 2 | 75 | 15.755 | 114.127 | 10.263 | 10.270 |
| 2 | 502 | 16.709 | 110.946 | 13.002 | 13.012 |
| 2 | 572 | 15.065 | 107.480 | 9.090 | 9.100 |
| 2 | 583 | 18.157 | 202.300 | 7.989 | 7.995 |
| 2 | 643 | 15.835 | 114.186 | 10.580 | 10.585 |
| 2 | 785 | 16.401 | 110.754 | 16.324 | 16.331 |
| 2 | 998 | 14.052 | 110.585 | 11.032 | 11.039 |
| 2 | 1069 | 13.013 | 107.536 | 12.906 | 12.918 |
| 2 | 1140 | 17.376 | 110.355 | 10.823 | 10.832 |
| 2 | 1210 | 17.264 | 107.593 | 8.292 | 8.301 |
| 2 | 1423 | 16.394 | 108.869 | 16.288 | 16.311 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 112 | 1.421 | 1.542 | 2.640 | 1 |
| 154 | 1.130 | 7.882 | 4.380 | 1 |
| 169 | 1.208 | 8.923 | 8.766 | 1 |
| 253 | 1.042 | 13.707 | 10.816 | 1 |
| 255 | 1.003 | 8.521 | 5.129 | 1 |
| 304 | 1.194 | 8.114 | 16.563 | 2 |
| 324 | 1.132 | 8.919 | 16.237 | 2 |
| 386 | 0.896 | 8.615 | 15.504 | 2 |
| 449 | 0.919 | 8.388 | 17.199 | 2 |
| 479 | 6.187 | 5.489 | 21.655 | 1 |
| 520 | 2.551 | 8.416 | 18.707 | 2 |
| 608 | 3.199 | 10.429 | 10.350 | 2 |
| 707 | 2.002 | 8.139 | 13.765 | 1 |
| 751 | 8.001 | 3.425 | 7.698 | 1 |
| 771 | 4.559 | 4.843 | 10.913 | 1 |
| 822 | 2.323 | 8.365 | 3.286 | 1 |
| 894 | 4.023 | 3.255 | 11.500 | 1 |
| 965 | 2.129 | 6.280 | 9.970 | 1 |
| 970 | 1.946 | 8.423 | 8.860 | 1 |
| 1036 | 7.012 | 4.224 | 5.379 | 1 |
| 1108 | 2.241 | 5.931 | 8.601 | 1 |
| 1199 | 6.402 | 3.700 | 18.537 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship336-event1.marked | 97 / 100 | 8.322 | 10.938 |
| ship336-event1.native | 97 / 97 | 8.346 | 12.380 |
| ship336-event2.native | 93 / 100 | 8.331 | 14.428 |
| ship336-new1.marked | 100 / 100 | 8.328 | 9.455 |
| ship336-new1.native | 94 / 100 | 8.343 | 14.935 |
| ship336-new2.native | 100 / 79 | 8.326 | 9.166 |
| ship336-old1.marked | 100 / 96 | 8.325 | 9.659 |
| ship336-old1.native | 58 / 93 | 8.336 | 18.446 |
| ship336-old2.native | 77 / 100 | 8.327 | 13.146 |
| ship336-queue1.marked | 100 / 100 | 8.334 | 11.742 |
| ship336-queue1.native | 99 / 100 | 8.328 | 10.338 |
| ship336-queue2.native | 100 / 100 | 8.326 | 9.068 |

## Event delivery

| Pass | High priority | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship336-event1.marked | 1 | 5 | 2 |
| ship336-event1.native | 1 | 3 | 1 |
| ship336-event2.native | 1 | 2 | 1 |
| ship336-new1.marked | 1 | 4 | 1 |
| ship336-new1.native | 1 | 6 | 0 |
| ship336-new2.native | 1 | 7 | 1 |
| ship336-old1.marked | 0 | 2 | 0 |
| ship336-old1.native | 0 | 2 | 4 |
| ship336-old2.native | 0 | 2 | 1 |
| ship336-queue1.marked | 1 | 2 | 0 |
| ship336-queue1.native | 1 | 2 | 0 |
| ship336-queue2.native | 1 | 4 | 0 |

## Interpretation

The adaptive candidate had eight late intervals already over budget at
first wake versus eleven on the paired baseline. Its maximum occurred
at ID 145 in pass one. The signal completed at 12.032 ms. A second wake
merged before the UI received the event at 24.535 ms. The callback
interval was 24.571 ms. The first wide Island opening exceeded the
limit in pass one but stayed below it in pass two.

The separate marked pass missed 22 IDs, six followed by multiple
accumulated updates. CPU load was 100% at both ends of that pass.
The paired baseline missed 15. No physical scanout claim is possible.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/world-timing.py`.
