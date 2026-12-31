# 4K frame timing and event delivery

All passes use a 3840 × 2160 secondary at 120 Hz and the existing 12-second animation. The primary stayed at 60 Hz. Both screens were verified at 60 Hz after the comparison. The threshold is strictly above 12.5 ms. The two CPU readings bracket each pass. Host load varies independently. Native counts and separate Desktop Duplication observations measure different stages.

## Clock comparison

Pilot compares both event implementations before the user interface changes. Release compares the two standard builds and the revised event option. The two native passes for each path reverse the order. The standard path uses the Windows message queue. The revised optional path retains a signal arriving between drawing and waiting. Either the UI claims it or the following tick transfers it to the queue. An event left signaled after a transfer cannot itself trigger a second draw.

| Series | Version | Clock | Mode | CPU % | Calls | p95 ms | Peak ms | Late | Events | Fallbacks | Unseen |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pilot | 0.3.21 | Event | native | 64/88 | 1437 | 8.89 | 18.15 | 10 | 1429 | 1 | — |
| Pilot | 0.3.22 | Event | native | 90/45 | 1437 | 8.80 | 19.98 | 4 | 1435 | 1 | — |
| Pilot | 0.3.22 | Event | native | 55/73 | 1435 | 8.82 | 19.18 | 11 | 1430 | 4 | — |
| Pilot | 0.3.21 | Event | native | 65/83 | 1433 | 9.03 | 28.28 | 16 | 1413 | 3 | — |
| Pilot | 0.3.22 | Event | marked | 59/45 | 1439 | 8.88 | 20.70 | 8 | 1437 | 1 | 24 |
| Pilot | 0.3.21 | Event | marked | 38/51 | 1439 | 8.83 | 20.34 | 13 | 1427 | 0 | 11 |
| Release | 0.3.21 | Queue | native | 53/53 | 1439 | 8.66 | 17.58 | 5 | 0 | 0 | — |
| Release | 0.3.22 | Queue | native | 45/85 | 1439 | 8.72 | 17.05 | 3 | 0 | 0 | — |
| Release | 0.3.22 | Event | native | 79/80 | 1437 | 8.93 | 22.36 | 11 | 1435 | 1 | — |
| Release | 0.3.22 | Event | native | 90/88 | 1436 | 8.77 | 21.64 | 11 | 1432 | 3 | — |
| Release | 0.3.22 | Queue | native | 81/32 | 1439 | 8.72 | 20.15 | 5 | 0 | 0 | — |
| Release | 0.3.21 | Queue | native | 49/82 | 1438 | 8.97 | 19.24 | 6 | 0 | 0 | — |
| Release | 0.3.21 | Queue | marked | 85/68 | 1433 | 8.89 | 41.86 | 11 | 0 | 0 | 12 |
| Release | 0.3.22 | Event | marked | 34/99 | 1440 | 8.67 | 16.78 | 5 | 1439 | 0 | 9 |
| Release | 0.3.22 | Queue | marked | 100/100 | 1440 | 8.81 | 16.04 | 6 | 0 | 0 | 4 |

| Series | Version | Clock | Native calls | Native late | Peak ms | Separate marked unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Pilot | 0.3.21 | Event | 2870 | 26 | 28.28 | 11 |
| Pilot | 0.3.22 | Event | 2872 | 15 | 19.98 | 24 |
| Release | 0.3.21 | Queue | 2877 | 11 | 19.24 | 12 |
| Release | 0.3.22 | Queue | 2878 | 8 | 20.15 | 4 |
| Release | 0.3.22 | Event | 2873 | 22 | 22.36 | 9 |

## Release default outliers

The default path is unchanged. The earlier total of 35 cannot be compared directly to a run with different host load. In this session the old default produced 11 late intervals, the new default eight and the new event path 22. Event delivery remains optional. These runs do not establish zero stalls.

| Pass | ID | Phase ms | Interval ms |
| ---: | ---: | ---: | ---: |
| 1 | 1058 | 107.946 | 13.332 |
| 1 | 1129 | 105.725 | 13.138 |
| 1 | 1414 | 109.820 | 17.048 |
| 2 | 669 | 114.189 | 12.945 |
| 2 | 882 | 111.192 | 16.478 |
| 2 | 1166 | 107.734 | 12.535 |
| 2 | 1237 | 112.942 | 20.149 |
| 2 | 1309 | 113.128 | 13.909 |

All eight late intervals fell in the 100–120 ms phase band. The separate marked pass missed these four IDs.

| ID | Callback to paint ms | Next paint ms | Late callback |
| ---: | ---: | ---: | --- |
| 406 | 0.755 | 4.539 | yes |
| 482 | 1.921 | 2.658 | yes |
| 619 | 9.238 | 5.016 | no |
| 1332 | 2.385 | 2.140 | yes |

## The 35 earlier intervals

The archived [0.3.21 release captures](WAKE.md) are replayed unchanged. Each row uses the first event of each kind in the interval. Times are milliseconds. Return and wake are offsets from the preceding callback and can overlap. Posting includes time off CPU. Retrieval measures the gap from the post return to dequeue. A negative value means the receiver ran before the posting thread recorded its return. A merged tick is another clock signal while a request is pending. Phase is computed on the original boot's 10 MHz counter.

| Pass | ID | Phase | Interval | Return | Wake | Posting | Retrieval | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4 | 109.93 | 15.812 | 0.821 | 8.821 | 5.753 | 1.103 | 0 |
| 1 | 75 | 105.55 | 13.206 | 1.884 | 13.102 | 0.040 | 0.021 | 0 |
| 1 | 146 | 107.25 | 17.273 | 0.745 | 8.289 | 3.514 | 5.370 | 1 |
| 1 | 159 | 232.91 | 26.254 | 1.052 | 8.306 | 0.157 | 17.696 | 1 |
| 1 | 177 | 396.37 | 19.792 | 19.023 | 4.997 | 0.008 | 14.659 | 1 |
| 1 | 215 | 113.20 | 15.590 | 6.471 | 14.562 | 0.252 | 0.749 | 0 |
| 1 | 428 | 112.69 | 14.261 | 6.463 | 8.541 | 2.527 | 0.251 | 0 |
| 1 | 478 | 530.65 | 15.591 | 1.715 | 8.356 | 0.264 | 6.943 | 0 |
| 1 | 499 | 110.67 | 14.186 | 14.002 | 10.462 | 0.013 | 3.682 | 0 |
| 1 | 570 | 113.61 | 19.329 | 1.621 | 13.442 | 0.123 | 1.706 | 1 |
| 1 | 711 | 105.85 | 15.512 | 1.690 | 8.124 | 5.603 | 1.737 | 0 |
| 1 | 783 | 109.13 | 12.650 | 2.112 | 10.197 | 2.077 | 0.281 | 0 |
| 1 | 925 | 106.92 | 14.630 | 0.799 | 9.812 | 1.024 | 3.774 | 0 |
| 1 | 996 | 111.15 | 20.160 | 1.994 | 10.829 | 8.397 | 0.818 | 0 |
| 1 | 1138 | 108.43 | 13.678 | 1.751 | 11.407 | 1.927 | 0.257 | 0 |
| 1 | 1209 | 107.69 | 15.230 | 1.478 | 8.229 | 6.595 | 0.306 | 0 |
| 1 | 1280 | 106.63 | 14.864 | 1.516 | 6.937 | 0.081 | 7.778 | 0 |
| 1 | 1352 | 112.76 | 16.100 | 1.433 | 9.982 | 5.412 | 0.575 | 0 |
| 1 | 1421 | 91.45 | 13.476 | 1.173 | 8.202 | 3.058 | 1.507 | 0 |
| 2 | 132 | 110.25 | 15.331 | 0.906 | 9.991 | 1.831 | 3.401 | 0 |
| 2 | 201 | 89.99 | 13.799 | 0.669 | 8.302 | 4.945 | 0.414 | 0 |
| 2 | 203 | 112.21 | 18.768 | 0.904 | 8.927 | 7.655 | 1.745 | 0 |
| 2 | 273 | 115.79 | 23.533 | 1.071 | 12.810 | 3.441 | 6.205 | 1 |
| 2 | 344 | 121.42 | 12.721 | 2.468 | 5.112 | 5.367 | 2.122 | 0 |
| 2 | 361 | 265.94 | 17.526 | 1.376 | 6.985 | 9.128 | 1.263 | 0 |
| 2 | 391 | 519.90 | 14.458 | 1.099 | 8.238 | 5.525 | 0.630 | 0 |
| 2 | 415 | 127.03 | 13.308 | 1.722 | 6.223 | 6.313 | 0.501 | 0 |
| 2 | 484 | 106.01 | 13.014 | 2.611 | 12.918 | 0.036 | 0.016 | 0 |
| 2 | 556 | 112.72 | 13.458 | 7.271 | 11.070 | 0.089 | 1.961 | 0 |
| 2 | 699 | 116.61 | 13.176 | 1.706 | 8.303 | 0.932 | 3.748 | 0 |
| 2 | 769 | 107.56 | 14.462 | 2.150 | 11.566 | 0.030 | 2.774 | 0 |
| 2 | 1054 | 106.10 | 12.993 | 1.148 | 9.764 | 0.027 | 3.160 | 0 |
| 2 | 1333 | 56.43 | 13.174 | 1.872 | 8.354 | 4.175 | 0.542 | 0 |
| 2 | 1339 | 111.25 | 18.068 | 1.370 | 10.405 | 7.035 | 0.478 | 0 |
| 2 | 1409 | 109.49 | 18.238 | 1.917 | 11.230 | 3.637 | 3.254 | 1 |

Of 35 intervals, 25 fell inside the original 100–120 ms phase band of the 593.75 ms period. Posting took at least 2 ms in 19 intervals and retrieval took at least 2 ms in 14. A second signal merged in 6. Only 2 had a previous draw return later than one refresh. These categories overlap. This separates observed delays without assigning a unique system cause.

## The 11 earlier missing markers

Each ID reached the paint probe. The last column is the accumulated update count of the first observed successor. The output gap spans the last earlier and first later observed IDs. Neither a missing ID nor the paint timestamp establishes physical scanout.

| ID | Phase ms | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 98.584 | 4.405 | 9.869 | 11.255 | 2 |
| 370 | 111.637 | 1.105 | 2.058 | 6.344 | 1 |
| 480 | 428.152 | 7.376 | 4.699 | 6.294 | 1 |
| 498 | 579.269 | 2.332 | 7.146 | 9.473 | 1 |
| 754 | 353.002 | 1.626 | 8.963 | 16.871 | 2 |
| 938 | 109.936 | 1.635 | 3.591 | 4.015 | 1 |
| 1196 | 490.616 | 7.259 | 2.280 | 16.570 | 1 |
| 1220 | 96.882 | 1.142 | 9.265 | 4.409 | 1 |
| 1291 | 109.560 | 1.586 | 3.603 | 7.193 | 1 |
| 1302 | 194.821 | 0.876 | 8.417 | 9.130 | 1 |
| 1309 | 257.282 | 1.947 | 3.927 | 9.621 | 1 |

IDs 14 and 754 were followed by samples containing two accumulated updates. Five IDs were followed by another paint in under half a refresh. The preview uses the first archived native pass. Run `python -X utf8 scripts/pacing-clock-report.py` from the repository root to verify the tables.
