# Material studio timing

Each native pass is twelve seconds. The late threshold is strictly above
12.5 ms. The output probe runs separately. Pass A moved the synchronous
cloak check after delivery. This increased the paired late count and was
removed. Pass B restores the original cloak checks and requests a higher
relative priority for the UI thread during sustained high-refresh Playback.
The worker uses a separate registration throughout. Pass B also had more
late intervals than its control. Both experiments were removed. Pass C is
the release candidate with the original scheduling and cloak checks.

## Previous release

| Pass | ID | Interval ms | Phase ms | First wake ms | First offer or post ms | UI receipt ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 40 | 14.892 | 112.342 | 9.826 | 9.833 | 14.865 |
| 1 | 111 | 13.113 | 108.528 | 11.194 | 11.201 | 13.075 |
| 1 | 182 | 18.368 | 111.815 | 12.172 | 12.183 | 18.344 |
| 1 | 252 | 14.544 | 105.833 | 9.664 | 9.675 | 14.506 |
| 1 | 324 | 12.909 | 110.459 | 10.550 | 10.557 | 12.879 |
| 1 | 609 | 13.424 | 111.073 | 13.356 | 13.367 | 13.401 |
| 1 | 751 | 12.632 | 106.160 | 11.351 | 11.361 | 12.597 |
| 1 | 965 | 12.692 | 108.370 | 12.630 | 12.640 | 12.666 |
| 1 | 1036 | 21.814 | 115.466 | 8.544 | 8.554 | 21.784 |
| 1 | 1106 | 12.724 | 104.317 | 10.343 | 10.353 | 12.687 |
| 1 | 1178 | 15.943 | 113.780 | 15.884 | 15.892 | 15.916 |
| 1 | 1319 | 17.727 | 111.413 | 16.095 | 16.107 | 17.703 |
| 1 | 1389 | 14.095 | 105.796 | 13.366 | 13.378 | 14.070 |
| 2 | 29 | 12.718 | 106.169 | 12.503 | 12.518 | 12.684 |
| 2 | 100 | 15.342 | 106.790 | 10.060 | 10.071 | 15.315 |
| 2 | 172 | 18.669 | 116.345 | 9.535 | 9.549 | 18.656 |
| 2 | 313 | 12.684 | 106.231 | 12.615 | 12.626 | 12.665 |
| 2 | 384 | 14.489 | 105.910 | 14.457 | 14.463 | 14.478 |
| 2 | 456 | 13.199 | 110.922 | 9.178 | 9.190 | 13.168 |
| 2 | 527 | 14.027 | 109.713 | 11.871 | 11.881 | 13.966 |
| 2 | 741 | 14.641 | 112.849 | 14.568 | 14.579 | 14.606 |
| 2 | 883 | 15.065 | 108.757 | 11.795 | 11.801 | 15.032 |
| 2 | 1026 | 15.205 | 113.055 | 9.542 | 9.549 | 15.181 |
| 2 | 1168 | 18.329 | 112.121 | 15.716 | 15.731 | 18.300 |
| 2 | 1310 | 12.728 | 110.693 | 9.811 | 9.821 | 12.684 |

All 25 intervals ended 100–120 ms into a recurring 593.75 ms period.
Ten exceeded the budget by the first worker wake. Moving a later window
query cannot recover these. The other fifteen crossed the threshold
after wake. These timestamps do not identify a single blocking call.

## Prior output samples

| ID | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: |
| 60 | 4.568 | 1.184 | 7.724 | 1 |
| 274 | 1.186 | 3.838 | 4.384 | 1 |
| 325 | 1.036 | 7.819 | 7.122 | 1 |
| 487 | 2.244 | 3.034 | 7.907 | 1 |
| 557 | 1.023 | 8.628 | 3.570 | 1 |
| 629 | 5.408 | 2.261 | 14.297 | 1 |
| 699 | 0.938 | 14.377 | 18.976 | 2 |
| 810 | 1.722 | 8.426 | 19.136 | 2 |
| 842 | 18.060 | 3.731 | 21.526 | 1 |
| 900 | 1.377 | 8.280 | 6.619 | 1 |
| 912 | 1.882 | 11.087 | 5.933 | 1 |
| 984 | 1.419 | 4.868 | 6.019 | 1 |
| 1056 | 1.935 | 3.139 | 3.283 | 1 |
| 1268 | 1.806 | 1.551 | 3.844 | 1 |
| 1339 | 3.654 | 3.973 | 11.364 | 2 |
| 1410 | 1.155 | 11.250 | 3.629 | 1 |

All sixteen IDs reached paint. IDs 60 and 1268 had a following paint
within two milliseconds. ID 842 took 18.060 ms to reach paint. The next
sample after 699, 810 and 1339 reported two accumulated updates. An
unseen marker cannot by itself establish a physical display drop.

## Paired 4K 120 Hz results

| Pass | Version | Late / intervals | Peak ms | In band | Unseen / painted | CPU before and after each native pass |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| A | 0.3.42 | 12 / 2875 | 21.811 | 12 | 20 / 1435 | 51 / 55, 59 / 59 |
| A | 0.3.43 | 17 / 2875 | 21.029 | 17 | 11 / 1439 | 59 / 56, 54 / 37 |
| B | 0.3.42 | 13 / 2876 | 19.608 | 13 | 10 / 1438 | 71 / 48, 37 / 76 |
| B | 0.3.43 | 18 / 2875 | 19.818 | 18 | 12 / 1440 | 65 / 60, 53 / 50 |
| C | 0.3.42 | 7 / 2877 | 15.219 | 7 | 4 / 1440 | 57 / 54, 39 / 21 |
| C | 0.3.43 | 9 / 2874 | 18.120 | 9 | 9 / 1440 | 43 / 43, 47 / 13 |

The dock and Island ran with the default material. This does not measure
the additional glass effects. Load can vary between passes. Desktop output
sampling cannot certify physical scanout. Replay with
`python -X utf8 scripts/materials-timing.py`.

## Release callback detail

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms | UI receipt ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 276 | 12.949 | 103.510 | 8.316 | 8.319 | 12.922 |
| 1 | 277 | 12.661 | 116.171 | 12.009 | 12.019 | 12.629 |
| 1 | 489 | 18.120 | 110.889 | 18.026 | 18.044 | 18.085 |
| 1 | 916 | 13.832 | 110.893 | 13.218 | 13.225 | 13.809 |
| 1 | 1058 | 14.650 | 107.588 | 12.973 | 12.980 | 14.613 |
| 1 | 1129 | 16.856 | 107.756 | 8.255 | 8.262 | 16.826 |
| 1 | 1271 | 13.499 | 108.641 | 11.073 | 11.089 | 13.467 |
| 1 | 1413 | 17.658 | 108.583 | 10.127 | 10.131 | 17.642 |
| 2 | 889 | 12.615 | 118.029 | 11.833 | 11.840 | 12.608 |

## Release output detail

| ID | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: |
| 35 | 2.441 | 6.495 | 2.643 | 1 |
| 107 | 0.810 | 9.669 | 9.171 | 1 |
| 320 | 2.845 | 6.448 | 8.748 | 1 |
| 393 | 0.569 | 5.239 | 2.670 | 1 |
| 748 | 4.946 | 1.577 | 8.498 | 1 |
| 890 | 3.131 | 10.503 | 18.543 | 2 |
| 961 | 3.373 | 6.984 | 11.218 | 1 |
| 1033 | 5.133 | 1.080 | 10.135 | 1 |
| 1104 | 5.344 | 3.853 | 7.220 | 1 |
