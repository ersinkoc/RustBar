# Markets timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 38 | 14.505 | 105.058 | 14.309 | 14.325 | 14.481 | 0.776 |
| 1 | 252 | 12.515 | 105.228 | 11.635 | 11.966 | 12.495 | 0.846 |
| 1 | 323 | 17.871 | 108.571 | 14.883 | 17.825 | 17.843 | 0.959 |
| 1 | 536 | 13.700 | 106.482 | 11.579 | 13.621 | 13.677 | 1.407 |
| 1 | 679 | 13.870 | 110.883 | 11.945 | 13.836 | 13.847 | 1.132 |
| 1 | 750 | 12.508 | 107.533 | 9.366 | 9.392 | 12.493 | 2.119 |
| 1 | 821 | 16.088 | 109.494 | 12.986 | 15.408 | 15.892 | 1.861 |
| 1 | 1390 | 15.164 | 108.267 | 15.101 | 15.122 | 15.139 | 1.275 |
| 2 | 195 | 15.489 | 108.373 | 14.474 | 15.432 | 15.455 | 0.894 |
| 2 | 266 | 13.388 | 104.270 | 13.302 | 13.328 | 13.367 | 0.893 |
| 2 | 409 | 13.583 | 108.672 | 12.290 | 12.313 | 13.563 | 1.040 |
| 2 | 653 | 17.720 | 364.964 | 8.273 | 8.294 | 17.693 | 3.273 |
| 2 | 693 | 14.035 | 109.150 | 11.621 | 11.645 | 14.023 | 1.664 |
| 2 | 764 | 17.435 | 110.520 | 15.575 | 17.399 | 17.408 | 2.767 |
| 2 | 835 | 12.793 | 103.844 | 10.559 | 10.576 | 12.773 | 1.300 |
| 2 | 978 | 13.441 | 108.627 | 13.382 | 13.403 | 13.417 | 1.446 |
| 2 | 1121 | 14.992 | 114.426 | 14.736 | 14.754 | 14.970 | 14.068 |

Sixteen of 17 delays ended within the recurring 100–120 ms band of
a 593.75 ms period. Nine already exceeded the limit on first wake.
At ID 323 signaling ended at 17.825 ms after a 14.883 ms wake.
At ID 653 the signal completed at 8.294 ms but the UI received it at
17.693 ms after a second wake merged. At ID 1121 the previous draw
itself took over 14 ms to return.

## Prior marked retry

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 236 | 98.550 | 1.011 | 10.636 | 12.046 | 1 |
| 307 | 96.172 | 0.689 | 9.528 | 5.801 | 1 |
| 379 | 108.021 | 0.800 | 4.173 | 5.854 | 1 |
| 481 | 364.567 | 6.498 | 6.643 | 21.056 | 1 |
| 521 | 105.611 | 7.960 | 3.857 | 4.853 | 1 |
| 592 | 96.839 | 1.323 | 11.645 | 8.592 | 2 |
| 664 | 104.192 | 1.317 | 10.727 | 4.276 | 1 |
| 1091 | 99.022 | 1.229 | 9.244 | 11.733 | 1 |
| 1162 | 97.208 | 1.446 | 10.308 | 15.189 | 1 |
| 1305 | 101.670 | 1.321 | 8.480 | 9.986 | 1 |
| 1438 | 22.344 | 1.447 | 7.757 | 6.563 | 1 |

All 11 IDs reached paint. IDs 481 and 521 took 6.498 and 7.960 ms
respectively. The output gap around 481 was 21.056 ms. Only the
successor to 592 reported two accumulated updates. The first and last
markers were present. None of this establishes physical scanout.

## Rejected bounded offer check

In the experimental build only, after a fast event the UI may check for an already published offer once
around 11 ms after delivery. A timeout without an offer returns to the
ordinary wait. No synthetic ticks or threshold changes are involved.

## Experimental private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 2 | 27.166 | 17.142 |
| queue | 720 | 0 | 23.916 | 16.942 |
| event | 719 | 3 | 28.285 | 17.018 |

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.38 control | 2873 | 30 | 26 | 29.167 | 30 | 0 |
| 0.3.39 experiment adaptive | 2876 | 30 | 25 | 18.293 | 24 | 2 |
| 0.3.39 experiment queue | 2869 | 28 | 28 | 25.245 | 45 | 0 |
| 0.3.39 experiment event | 2871 | 23 | 23 | 24.008 | 14 | 1 |
| 0.3.38 paired control | 2871 | 25 | 24 | 19.988 | 38 | 2 |
| 0.3.39 final adaptive | 2872 | 22 | 22 | 20.826 | 33 | 1 |

## Final adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 64 | 20.826 | 114.672 | 14.381 | 14.387 |
| 1 | 134 | 19.743 | 111.574 | 13.298 | 13.312 |
| 1 | 490 | 13.185 | 111.321 | 12.003 | 12.018 |
| 1 | 632 | 14.990 | 109.016 | 14.925 | 14.937 |
| 1 | 703 | 17.230 | 109.247 | 15.374 | 15.386 |
| 1 | 987 | 13.279 | 105.453 | 12.727 | 12.739 |
| 1 | 1201 | 18.318 | 112.649 | 12.971 | 12.983 |
| 1 | 1271 | 13.957 | 106.281 | 13.876 | 13.889 |
| 1 | 1342 | 14.343 | 104.512 | 8.284 | 8.288 |
| 1 | 1413 | 14.532 | 111.003 | 14.459 | 14.466 |
| 2 | 90 | 14.557 | 110.719 | 11.165 | 11.182 |
| 2 | 161 | 12.672 | 106.815 | 12.603 | 12.615 |
| 2 | 232 | 14.352 | 106.509 | 11.870 | 11.879 |
| 2 | 375 | 14.016 | 110.284 | 9.039 | 9.052 |
| 2 | 446 | 14.822 | 109.044 | 14.762 | 14.782 |
| 2 | 517 | 16.923 | 109.044 | 8.272 | 8.277 |
| 2 | 659 | 14.561 | 110.890 | 12.227 | 12.235 |
| 2 | 872 | 14.613 | 113.138 | 8.520 | 8.534 |
| 2 | 1014 | 12.845 | 107.181 | 12.768 | 12.777 |
| 2 | 1157 | 14.210 | 112.848 | 11.472 | 11.482 |
| 2 | 1228 | 19.274 | 115.844 | 10.569 | 10.574 |
| 2 | 1298 | 15.929 | 110.408 | 8.242 | 8.249 |

## Final adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 115 | 0.788 | 7.574 | 5.101 | 1 |
| 245 | 0.686 | 8.491 | 4.531 | 1 |
| 327 | 0.437 | 12.935 | 12.332 | 1 |
| 398 | 0.624 | 11.912 | 3.096 | 1 |
| 475 | 0.676 | 8.065 | 14.740 | 2 |
| 480 | 6.496 | 5.263 | 19.569 | 1 |
| 489 | 2.976 | 7.843 | 8.141 | 1 |
| 577 | 1.639 | 8.706 | 4.980 | 1 |
| 591 | 1.710 | 9.305 | 5.322 | 1 |
| 607 | 2.493 | 8.652 | 9.768 | 1 |
| 611 | 2.004 | 12.368 | 6.268 | 1 |
| 625 | 1.785 | 8.587 | 7.386 | 1 |
| 639 | 2.222 | 8.234 | 10.519 | 1 |
| 683 | 3.765 | 3.932 | 8.451 | 1 |
| 727 | 3.443 | 7.798 | 7.622 | 1 |
| 756 | 2.233 | 8.125 | 8.339 | 1 |
| 842 | 3.089 | 7.423 | 9.223 | 1 |
| 849 | 3.351 | 7.163 | 6.478 | 1 |
| 851 | 2.603 | 2.075 | 9.362 | 1 |
| 896 | 6.499 | 4.096 | 8.116 | 1 |
| 903 | 2.801 | 6.860 | 6.650 | 1 |
| 939 | 2.341 | 8.286 | 6.348 | 1 |
| 967 | 0.999 | 10.008 | 12.486 | 1 |
| 971 | 1.413 | 8.224 | 8.772 | 1 |
| 1090 | 1.831 | 8.657 | 7.540 | 1 |
| 1109 | 1.448 | 6.424 | 7.816 | 1 |
| 1146 | 1.589 | 8.274 | 10.016 | 1 |
| 1185 | 1.789 | 7.679 | 8.947 | 1 |
| 1198 | 6.177 | 3.578 | 23.062 | 1 |
| 1210 | 1.454 | 8.987 | 8.758 | 1 |
| 1251 | 2.423 | 8.822 | 7.915 | 1 |
| 1402 | 0.874 | 8.555 | 6.006 | 1 |
| 1405 | 1.842 | 8.253 | 9.838 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| final339-new1.marked | 79 / 66 | 8.326 | 8.998 |
| final339-new1.native | 50 / 57 | 8.333 | 13.185 |
| final339-new2.native | 79 / 57 | 8.328 | 9.089 |
| final339-old1.marked | 74 / 79 | 8.321 | 14.178 |
| final339-old1.native | 60 / 100 | 8.324 | 8.900 |
| final339-old2.native | 99 / 91 | 8.334 | 12.157 |
| ship339-event1.marked | 77 / 83 | 8.326 | 28.945 |
| ship339-event1.native | 64 / 88 | 8.328 | 22.583 |
| ship339-event2.native | 100 / 100 | 8.329 | 10.363 |
| ship339-new1.marked | 77 / 43 | 8.322 | 10.429 |
| ship339-new1.native | 67 / 88 | 8.323 | 14.072 |
| ship339-new2.native | 83 / 97 | 8.334 | 12.260 |
| ship339-old1.marked | 85 / 85 | 8.329 | 9.647 |
| ship339-old1.native | 96 / 71 | 8.323 | 29.167 |
| ship339-old2.native | 97 / 90 | 8.332 | 15.771 |
| ship339-queue1.marked | 88 / 72 | 8.328 | 10.851 |
| ship339-queue1.native | 94 / 45 | 8.332 | 8.432 |
| ship339-queue2.native | 46 / 100 | 8.324 | 16.484 |

## Event delivery

| Pass | Recovered offers | Merged | Fallback |
| --- | ---: | ---: | ---: |
| final339-new1.marked | 0 | 6 | 0 |
| final339-new1.native | 0 | 6 | 0 |
| final339-new2.native | 0 | 4 | 0 |
| final339-old1.marked | 0 | 6 | 1 |
| final339-old1.native | 0 | 3 | 0 |
| final339-old2.native | 0 | 6 | 1 |
| ship339-event1.marked | 0 | 3 | 2 |
| ship339-event1.native | 0 | 1 | 2 |
| ship339-event2.native | 0 | 3 | 0 |
| ship339-new1.marked | 0 | 2 | 0 |
| ship339-new1.native | 0 | 3 | 1 |
| ship339-new2.native | 0 | 2 | 0 |
| ship339-old1.marked | 0 | 3 | 0 |
| ship339-old1.native | 0 | 6 | 1 |
| ship339-old2.native | 0 | 3 | 1 |
| ship339-queue1.marked | 0 | 3 | 0 |
| ship339-queue1.native | 0 | 5 | 0 |
| ship339-queue2.native | 0 | 3 | 0 |

## Interpretation

The bounded check never claimed a pending offer on timeout. Both
adaptive builds recorded 30 late callbacks during that experiment.
The check was removed. The final build retains 0.3.38 scheduling.

All 22 final delays ended in the recurring band. At ID 64 the worker
woke at 14.381 ms, completed signaling at 14.427 ms and the UI received
the event at 20.786 ms. At ID 517 in pass two the signal completed at
8.282 ms but receipt took until 16.886 ms. Both late compositor wakes
and delays after signaling remain visible.

The marked pass observed 1,404 distinct IDs out of 1,437 including both
endpoints. All 33 unseen IDs reached paint. A single successor reported
multiple updates. The paired baseline missed 38 IDs. Variable CPU load
and the higher peak on the final candidate prevent a claim of a stable
improvement. The 17 late callbacks and 11 unseen IDs in the previous
archive remain a better result than this run.

Both 4K monitors returned to 60 Hz. Replay with
`python -X utf8 scripts/markets-timing.py`.
