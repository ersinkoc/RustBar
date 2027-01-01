# Utilities timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4 | 13.557 | 112.147 | 13.467 | 13.500 | 13.522 | 7.685 |
| 1 | 75 | 19.370 | 115.895 | 11.203 | 11.233 | 19.336 | 1.251 |
| 1 | 145 | 24.571 | 119.064 | 12.012 | 12.032 | 24.535 | 1.722 |
| 1 | 215 | 14.001 | 106.400 | 13.825 | 13.902 | 13.944 | 1.363 |
| 1 | 429 | 17.349 | 111.892 | 8.488 | 15.740 | 17.312 | 1.679 |
| 1 | 479 | 14.935 | 534.542 | 8.202 | 8.220 | 14.909 | 12.753 |
| 1 | 784 | 14.482 | 107.071 | 11.879 | 14.374 | 14.417 | 3.336 |
| 1 | 1069 | 15.711 | 108.415 | 15.617 | 15.632 | 15.669 | 2.120 |
| 1 | 1283 | 13.964 | 108.872 | 13.862 | 13.888 | 13.909 | 2.389 |
| 1 | 1354 | 15.593 | 108.586 | 11.893 | 14.569 | 15.542 | 3.308 |
| 1 | 1411 | 12.607 | 580.411 | 8.240 | 8.260 | 12.555 | 2.775 |
| 1 | 1425 | 18.428 | 109.175 | 8.193 | 8.208 | 18.374 | 2.727 |
| 2 | 3 | 13.071 | 104.930 | 12.018 | 12.028 | 13.045 | 0.942 |
| 2 | 75 | 15.755 | 114.127 | 10.263 | 10.275 | 15.678 | 5.287 |
| 2 | 502 | 16.709 | 110.946 | 13.002 | 13.500 | 16.667 | 3.112 |
| 2 | 572 | 15.065 | 107.480 | 9.090 | 9.104 | 15.031 | 1.655 |
| 2 | 583 | 18.157 | 202.300 | 7.989 | 7.996 | 18.144 | 17.948 |
| 2 | 643 | 15.835 | 114.186 | 10.580 | 13.630 | 15.801 | 8.245 |
| 2 | 785 | 16.401 | 110.754 | 16.324 | 16.341 | 16.370 | 1.857 |
| 2 | 998 | 14.052 | 110.585 | 11.032 | 11.181 | 14.012 | 2.321 |
| 2 | 1069 | 13.013 | 107.536 | 12.906 | 12.925 | 12.964 | 2.179 |
| 2 | 1140 | 17.376 | 110.355 | 10.823 | 10.858 | 17.337 | 3.027 |
| 2 | 1210 | 17.264 | 107.593 | 8.292 | 17.065 | 17.220 | 2.251 |
| 2 | 1423 | 16.394 | 108.869 | 16.288 | 16.320 | 16.348 | 1.801 |

Of 24 delays, 21 ended in the 100–120 ms band of a 593.75 ms period.
Eight were over budget at first wake. In pass one at ID 145 the prior
draw returned at 1.722 ms and signaling finished at 12.032 ms. Another
wake at 17.845 ms merged before receipt at 24.535 ms. IDs 75 and 1425
also merged. In pass two at ID 583 the worker woke at 7.99 ms but
the previous draw returned at 17.95 ms. Queue delivery followed at
18.14 ms. A dash indicates a missing timestamp within that interval.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 112 | 108.074 | 1.421 | 1.542 | 2.640 | 1 |
| 154 | 451.896 | 1.130 | 7.882 | 4.380 | 1 |
| 169 | 576.601 | 1.208 | 8.923 | 8.766 | 1 |
| 253 | 97.290 | 1.042 | 13.707 | 10.816 | 1 |
| 255 | 113.874 | 1.003 | 8.521 | 5.129 | 1 |
| 304 | 522.696 | 1.194 | 8.114 | 16.563 | 2 |
| 324 | 95.869 | 1.132 | 8.919 | 16.237 | 2 |
| 386 | 17.925 | 0.896 | 8.615 | 15.504 | 2 |
| 449 | 551.274 | 0.919 | 8.388 | 17.199 | 2 |
| 479 | 213.079 | 6.187 | 5.489 | 21.655 | 1 |
| 520 | 551.072 | 2.551 | 8.416 | 18.707 | 2 |
| 608 | 97.398 | 3.199 | 10.429 | 10.350 | 2 |
| 707 | 327.452 | 2.002 | 8.139 | 13.765 | 1 |
| 751 | 106.453 | 8.001 | 3.425 | 7.698 | 1 |
| 771 | 271.307 | 4.559 | 4.843 | 10.913 | 1 |
| 822 | 98.835 | 2.323 | 8.365 | 3.286 | 1 |
| 894 | 113.182 | 4.023 | 3.255 | 11.500 | 1 |
| 965 | 108.005 | 2.129 | 6.280 | 9.970 | 1 |
| 970 | 144.133 | 1.946 | 8.423 | 8.860 | 1 |
| 1036 | 105.502 | 7.012 | 4.224 | 5.379 | 1 |
| 1108 | 109.535 | 2.241 | 5.931 | 8.601 | 1 |
| 1199 | 275.805 | 6.402 | 3.700 | 18.537 | 1 |

All 22 IDs reached paint. Six successors reported two accumulated
updates. Another paint followed ID 112 after 1.542 ms. IDs 751 and
1036 took more than 7 ms to reach paint. Output sampling cannot
establish physical scanout.

## Rejected scheduling experiment

After twelve fast frames the experimental UI requests high relative Playback
priority for the duration of the registration. Worker policy, clock
source and the 12.5 ms threshold are unchanged.

## Private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 1 | 27.879 | 16.934 |
| queue | 719 | 0 | 24.884 | 17.076 |
| event | 719 | 1 | 29.646 | 17.140 |

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied. The final adaptive build ran separately after the experiment.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.36 adaptive | 2878 | 8 | 8 | 17.277 | 8 | 1 |
| 0.3.37 experiment adaptive | 2878 | 12 | 11 | 17.805 | 9 | 0 |
| 0.3.37 experiment queue | 2877 | 11 | 11 | 20.437 | 10 | 1 |
| 0.3.37 experiment event | 2878 | 12 | 12 | 28.107 | 7 | 1 |
| 0.3.37 final adaptive | 2879 | 7 | 7 | 18.943 | 7 | 0 |

## Final adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 218 | 13.099 | 105.806 | 12.883 | 12.889 |
| 1 | 788 | 12.913 | 105.856 | 10.758 | 10.767 |
| 2 | 288 | 15.097 | 106.582 | 13.877 | 13.897 |
| 2 | 787 | 18.943 | 112.579 | 9.472 | 9.481 |
| 2 | 1001 | 12.916 | 117.348 | 8.758 | 8.764 |
| 2 | 1214 | 13.474 | 111.430 | 9.156 | 9.163 |
| 2 | 1427 | 13.456 | 105.278 | 13.387 | 13.395 |

## Final adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 294 | 2.519 | 3.488 | 15.253 | 1 |
| 508 | 8.415 | 1.609 | 7.576 | 1 |
| 792 | 0.946 | 6.114 | 4.385 | 1 |
| 863 | 11.943 | 2.234 | 13.993 | 1 |
| 934 | 1.135 | 11.331 | 3.292 | 1 |
| 1248 | 1.608 | 8.093 | 5.530 | 1 |
| 1290 | 1.604 | 2.065 | 8.617 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| final337-new1.marked | 45 / 65 | 8.329 | 8.424 |
| final337-new1.native | 62 / 65 | 8.339 | 8.424 |
| final337-new2.native | 56 / 57 | 8.337 | 8.415 |
| ship337-event1.marked | 49 / 65 | 8.325 | 8.805 |
| ship337-event1.native | 53 / 51 | 8.332 | 8.727 |
| ship337-event2.native | 66 / 37 | 8.327 | 9.758 |
| ship337-new1.marked | 60 / 51 | 8.331 | 15.873 |
| ship337-new1.native | 88 / 46 | 8.332 | 9.757 |
| ship337-new2.native | 43 / 41 | 8.327 | 8.420 |
| ship337-old1.marked | 51 / 30 | 8.333 | 10.137 |
| ship337-old1.native | 74 / 94 | 8.333 | 11.626 |
| ship337-old2.native | 45 / 49 | 8.330 | 8.579 |
| ship337-queue1.marked | 31 / 55 | 8.335 | 8.544 |
| ship337-queue1.native | 60 / 60 | 8.326 | 9.011 |
| ship337-queue2.native | 52 / 65 | 8.329 | 8.470 |

## Event delivery

| Pass | Worker high priority | Merged | Fallback |
| --- | ---: | ---: | ---: |
| final337-new1.marked | 1 | 4 | 1 |
| final337-new1.native | 1 | 3 | 0 |
| final337-new2.native | 1 | 2 | 0 |
| ship337-event1.marked | 1 | 3 | 1 |
| ship337-event1.native | 1 | 2 | 2 |
| ship337-event2.native | 1 | 3 | 1 |
| ship337-new1.marked | 1 | 1 | 0 |
| ship337-new1.native | 1 | 1 | 0 |
| ship337-new2.native | 1 | 3 | 0 |
| ship337-old1.marked | 1 | 1 | 0 |
| ship337-old1.native | 1 | 5 | 0 |
| ship337-old2.native | 1 | 1 | 0 |
| ship337-queue1.marked | 1 | 1 | 0 |
| ship337-queue1.native | 1 | 1 | 0 |
| ship337-queue2.native | 1 | 2 | 0 |

## Interpretation

The UI priority experiment was rejected. Its adaptive runs had 12 late
intervals versus eight on 0.3.36. The final build retains the 0.3.36
scheduling policy. The 60 Hz control used the experimental binary.

All seven final delays ended in the recurring band. Three were late
on first wake. In pass two at ID 787 the prior draw returned at 1.308 ms,
the signal completed at 11.021 ms and the UI received it at 18.913 ms,
after another wake merged. This locates the longest gap after signaling
without identifying the scheduling cause.

All seven missing final IDs reached paint. IDs 508 and 863 took over
8 ms to get there. Each successor reported one accumulated update.
The peak interval exceeded the paired baseline. Different CPU loads
and run order prevent attributing the lower counts to an improvement.
Both 4K monitors were verified at 60 Hz after testing.

Replay with `python -X utf8 scripts/utilities-timing.py`.
