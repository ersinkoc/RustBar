# 120 Hz interval audit · 0.3.10

Each run follows the compositor for 12 seconds on a 3840 × 2160 secondary display.
The native run has no output reader. The marked run draws a sequence number
and reads it back through Desktop Duplication. The two runs cannot be aligned
by frame ID. Neither timing series proves optical display delivery.

| Version | Run | Callbacks | Per second | Median ms | p95 ms | Max ms | Over 12.5 ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.9 | Native | 1439 | 119.92 | 8.300 | 9.821 | 16.311 | 6 |
| 0.3.9 | Marked | 1430 | 119.17 | 8.338 | 10.017 | 50.651 | 10 |
| 0.3.10 trial | Native | 1430 | 119.17 | 8.355 | 10.441 | 19.588 | 16 |
| 0.3.10 trial | Marked | 1373 | 114.42 | 8.439 | 12.522 | 325.380 | 71 |
| 0.3.10 | Native | 1432 | 119.33 | 8.323 | 10.155 | 20.053 | 19 |
| 0.3.10 | Marked | 1420 | 118.33 | 8.343 | 10.281 | 73.910 | 15 |

## Output coverage

| Scene | Native long intervals | Marked callbacks | Painted IDs | Observed IDs | Unconfirmed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dock | 6 | 471 | 471 | 469 | 2 |
| Expansion | 7 | 469 | 469 | 449 | 20 |
| Pages | 6 | 480 | 480 | 469 | 11 |

Of 1420 marked callbacks, 1420 reached the marker paint function.
The reader saw **1387** distinct IDs. 33 painted IDs remain
unconfirmed and 0 callbacks have no recorded paint.
The reader recorded 0 updates with multiple accumulated frames.
The new reader uses three staging textures and drains outstanding copies at exit.
Host load and the cost of the observer vary between runs.

The [standby trial](benchmarks/output-0.3.10/standby) kept the taller Island
surface allocated even when only the dock was visible. The reader observed
1224 of 1373 IDs in that run. A 325 ms callback gap
occurred while the observer was active. The trial did not establish a benefit,
so the release candidate retains the 68-pixel dock and resizes on first expansion.
The final build shares group keys within a draw and releases each retired
process icon once per inventory update.

## Long native intervals in 0.3.10

| Callback | Scene | Elapsed s | Gap ms |
| ---: | --- | ---: | ---: |
| 78 | Dock | 0.647 | 13.969 |
| 220 | Dock | 1.832 | 15.158 |
| 291 | Dock | 2.432 | 14.513 |
| 330 | Dock | 2.764 | 13.527 |
| 361 | Dock | 3.024 | 14.242 |
| 362 | Dock | 3.037 | 12.795 |
| 480 | Expansion | 4.028 | 20.053 |
| 501 | Expansion | 4.209 | 16.751 |
| 532 | Expansion | 4.475 | 16.021 |
| 643 | Expansion | 5.399 | 15.467 |
| 713 | Expansion | 5.994 | 17.987 |
| 727 | Expansion | 6.114 | 12.591 |
| 927 | Expansion | 7.772 | 13.737 |
| 997 | Pages | 8.365 | 14.306 |
| 1140 | Pages | 9.557 | 14.386 |
| 1211 | Pages | 10.149 | 14.919 |
| 1281 | Pages | 10.740 | 15.094 |
| 1351 | Pages | 11.331 | 13.023 |
| 1423 | Pages | 11.930 | 13.021 |

## The six long native intervals in 0.3.9

| Callback | Scene | Elapsed s | Gap ms |
| ---: | --- | ---: | ---: |
| 180 | Dock | 1.497 | 12.701 |
| 270 | Dock | 2.256 | 14.511 |
| 322 | Dock | 2.689 | 13.968 |
| 481 | Expansion | 4.017 | 15.418 |
| 535 | Expansion | 4.475 | 16.311 |
| 893 | Expansion | 7.440 | 14.493 |

## The 27 unconfirmed IDs in the 0.3.9 marked run

The preceding and following gaps use callback timestamps. The last columns
show the nearest decoded IDs on either side of the gap and the accumulated
count on the next decoded update. Consecutive missing IDs share a bracket.

| ID | Scene | Time s | Before ms | After ms | Observed bracket | Accumulated |
| ---: | --- | ---: | ---: | ---: | --- | ---: |
| 215 | Dock | 1.822 | 10.897 | 5.048 | 214–216 | 1 |
| 287 | Dock | 2.423 | 13.990 | 2.299 | 286–288 | 1 |
| 358 | Dock | 3.014 | 12.971 | 4.837 | 357–359 | 1 |
| 450 | Dock | 3.786 | 9.101 | 6.978 | 449–451 | 2 |
| 476 | Expansion | 4.002 | 9.300 | 13.710 | 475–477 | 1 |
| 499 | Expansion | 4.204 | 9.687 | 4.003 | 498–500 | 1 |
| 517 | Expansion | 4.355 | 10.278 | 4.114 | 516–518 | 1 |
| 569 | Expansion | 4.785 | 7.741 | 9.355 | 568–570 | 1 |
| 573 | Expansion | 4.821 | 12.023 | 4.706 | 572–574 | 1 |
| 596 | Expansion | 5.007 | 5.566 | 2.974 | 595–597 | 1 |
| 636 | Expansion | 5.377 | 7.897 | 10.788 | 635–637 | 1 |
| 697 | Expansion | 5.888 | 11.015 | 4.824 | 696–698 | 1 |
| 779 | Expansion | 6.571 | 10.943 | 6.558 | 778–780 | 1 |
| 832 | Expansion | 7.008 | 6.481 | 2.292 | 831–833 | 1 |
| 851 | Expansion | 7.160 | 7.067 | 7.693 | 850–852 | 1 |
| 882 | Expansion | 7.420 | 10.722 | 5.295 | 881–883 | 1 |
| 923 | Expansion | 7.764 | 12.067 | 2.658 | 922–924 | 1 |
| 994 | Pages | 8.356 | 13.406 | 2.629 | 993–995 | 1 |
| 1066 | Pages | 8.955 | 9.663 | 3.322 | 1065–1068 | 2 |
| 1067 | Pages | 8.958 | 3.322 | 10.561 | 1065–1068 | 2 |
| 1102 | Pages | 9.253 | 9.048 | 8.098 | 1101–1103 | 2 |
| 1136 | Pages | 9.535 | 8.341 | 10.188 | 1135–1137 | 2 |
| 1278 | Pages | 10.729 | 10.453 | 5.313 | 1277–1279 | 1 |
| 1308 | Pages | 10.980 | 11.334 | 4.194 | 1307–1309 | 1 |
| 1342 | Pages | 11.263 | 10.484 | 4.307 | 1341–1343 | 1 |
| 1349 | Pages | 11.323 | 12.601 | 3.966 | 1348–1350 | 1 |
| 1420 | Pages | 11.910 | 8.108 | 9.698 | 1419–1421 | 1 |

5 IDs precede an accumulated update. For 9 IDs the next callback
arrived in less than half a refresh period. These observations can overlap.
ID 476 coincides with the first expansion. The earlier capture had no paint log,
so no single cause can be assigned to these gaps. Missing markers are not a
count of dropped frames.

Replay both [old](benchmarks/output-0.3.9) and [new](benchmarks/output-0.3.10)
samples with `python scripts/interval-report.py`. See [hardware checks](RELEASING.md).

## Time between marker paints in 0.3.10

The threshold is half a refresh period at 120 Hz. Each row uses the first
paint of an ID. The pair count excludes IDs without a following paint.

| Output status | Comparable pairs | Next paint under 4.17 ms | Median callback to paint ms |
| --- | ---: | ---: | ---: |
| Unconfirmed | 33 | 18 | 1.384 |
| Observed | 1386 | 3 | 0.896 |

This association cannot establish whether the compositor combined frames
or the observer missed them. GPUI paint is a CPU timestamp.

| Unconfirmed ID | Scene | Callback to paint ms | Next paint ms |
| ---: | --- | ---: | ---: |
| 120 | Dock | 0.881 | 2.314 |
| 333 | Dock | 0.820 | 2.384 |
| 472 | Expansion | 4.572 | 10.518 |
| 600 | Expansion | 70.132 | 4.558 |
| 608 | Expansion | 3.012 | 3.560 |
| 610 | Expansion | 2.520 | 4.055 |
| 614 | Expansion | 1.384 | 4.340 |
| 678 | Expansion | 1.039 | 3.157 |
| 692 | Expansion | 1.077 | 3.566 |
| 702 | Expansion | 2.242 | 2.710 |
| 710 | Expansion | 1.943 | 7.031 |
| 715 | Expansion | 1.552 | 7.079 |
| 721 | Expansion | 1.987 | 4.574 |
| 732 | Expansion | 1.296 | 3.716 |
| 784 | Expansion | 2.302 | 3.413 |
| 822 | Expansion | 1.155 | 4.587 |
| 824 | Expansion | 1.664 | 3.604 |
| 867 | Expansion | 1.528 | 5.006 |
| 878 | Expansion | 1.649 | 6.015 |
| 892 | Expansion | 1.501 | 3.060 |
| 912 | Expansion | 1.014 | 5.069 |
| 927 | Expansion | 1.034 | 5.313 |
| 1034 | Pages | 2.495 | 3.297 |
| 1105 | Pages | 1.128 | 3.165 |
| 1124 | Pages | 0.903 | 3.907 |
| 1181 | Pages | 3.051 | 4.868 |
| 1224 | Pages | 1.056 | 4.301 |
| 1304 | Pages | 1.293 | 4.297 |
| 1320 | Pages | 1.173 | 2.244 |
| 1345 | Pages | 1.080 | 3.478 |
| 1379 | Pages | 1.111 | 3.396 |
| 1390 | Pages | 0.886 | 7.082 |
| 1393 | Pages | 1.499 | 2.259 |
