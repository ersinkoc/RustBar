# Dock shapes and first wide Island opening

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.27 adaptive | 2880 | 10 | 8 | 16.185 | 23 |
| 0.3.27 adaptive | 2876 | 19 | 17 | 23.672 | 12 |
| 0.3.28 adaptive | 2879 | 11 | 11 | 19.468 | 9 |
| 0.3.28 queue | 2879 | 13 | 13 | 17.350 | 7 |
| 0.3.28 event | 2877 | 13 | 11 | 17.407 | 12 |

## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship327 | 1 | 135 | 12.999 | 105.434 | 11.253 | — | — | 0.003 | 0 |
| ship327 | 1 | 482 | 13.428 | 28.974 | 8.283 | 0.028 | 5.069 | 0.005 | 0 |
| ship327 | 1 | 563 | 12.774 | 109.639 | 9.518 | 0.008 | 3.226 | 0.005 | 0 |
| ship327 | 1 | 990 | 13.803 | 106.583 | 13.725 | — | — | 0.005 | 0 |
| ship327 | 1 | 1204 | 16.185 | 111.115 | 10.8 | — | — | 0.004 | 0 |
| ship327 | 2 | 302 | 16.108 | 110.296 | 8.314 | — | — | 0.005 | 0 |
| ship327 | 2 | 482 | 14.471 | 421.240 | 8.268 | 0.009 | 6.162 | 0.004 | 0 |
| ship327 | 2 | 1157 | 13.660 | 108.129 | 11.802 | — | — | 0.005 | 0 |
| ship327 | 2 | 1228 | 12.949 | 105.345 | 12.887 | — | — | 0.005 | 0 |
| ship327 | 2 | 1371 | 13.756 | 110.409 | 8.42 | — | — | 0.039 | 0 |
| ship328 | 1 | 55 | 13.892 | 107.701 | 10.651 | — | — | 0.003 | 0 |
| ship328 | 1 | 126 | 13.812 | 105.443 | 12.256 | — | — | 0.005 | 0 |
| ship328 | 1 | 340 | 16.363 | 110.164 | 8.771 | — | — | 0.007 | 0 |
| ship328 | 1 | 411 | 15.305 | 107.093 | 9.807 | — | — | 0.004 | 0 |
| ship328 | 1 | 910 | 15.897 | 109.898 | 8.262 | — | — | 0.005 | 0 |
| ship328 | 1 | 981 | 13.850 | 105.804 | 12.191 | — | — | 0.003 | 0 |
| ship328 | 2 | 537 | 14.902 | 108.457 | 11.106 | — | — | 0.005 | 0 |
| ship328 | 2 | 893 | 12.620 | 104.187 | 12.564 | — | — | 0.003 | 0 |
| ship328 | 2 | 1107 | 13.145 | 106.901 | 13.027 | — | — | 0.008 | 0 |
| ship328 | 2 | 1178 | 19.468 | 111.281 | 12.038 | 0.468 | 0.261 | 0.006 | 0 |
| ship328 | 2 | 1320 | 16.382 | 112.333 | 13.502 | — | — | 0.006 | 0 |

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship327 | 31 | 0.699 | 12.654 | 7.577 | 1 |
| ship327 | 32 | 1.046 | 3.853 | 7.577 | 1 |
| ship327 | 42 | 1.282 | 7.813 | 18.313 | 2 |
| ship327 | 102 | 0.844 | 9.080 | 5.204 | 1 |
| ship327 | 212 | 0.704 | 8.735 | 17.778 | 2 |
| ship327 | 244 | 0.684 | 8.456 | 6.721 | 1 |
| ship327 | 387 | 0.782 | 1.372 | 2.643 | 1 |
| ship327 | 403 | 1.395 | 7.432 | 15.066 | 2 |
| ship327 | 458 | 0.630 | 4.353 | 3.814 | 1 |
| ship327 | 480 | 6.999 | 7.000 | 5.682 | 1 |
| ship327 | 526 | 1.899 | 7.470 | 7.432 | 1 |
| ship327 | 534 | 2.369 | 8.169 | 5.474 | 1 |
| ship327 | 669 | 1.612 | 11.158 | 13.325 | 2 |
| ship327 | 719 | 2.146 | 8.382 | 9.963 | 1 |
| ship327 | 723 | 2.160 | 7.568 | 5.899 | 1 |
| ship327 | 729 | 2.377 | 8.041 | 9.093 | 1 |
| ship327 | 735 | 1.924 | 8.453 | 6.318 | 1 |
| ship327 | 741 | 4.216 | 7.413 | 8.081 | 1 |
| ship327 | 883 | 8.183 | 4.311 | 7.171 | 1 |
| ship327 | 1097 | 1.380 | 1.557 | 7.166 | 1 |
| ship327 | 1111 | 1.063 | 8.255 | 16.277 | 2 |
| ship327 | 1381 | 4.889 | 5.021 | 14.202 | 1 |
| ship327 | 1432 | 1.342 | 7.932 | 5.294 | 1 |
| ship328 | 480 | 6.555 | 4.613 | 20.217 | 1 |
| ship328 | 513 | 2.161 | 8.110 | 7.574 | 1 |
| ship328 | 643 | 5.677 | 5.541 | 11.788 | 1 |
| ship328 | 645 | 1.682 | 9.155 | 6.657 | 1 |
| ship328 | 857 | 1.816 | 11.023 | 8.118 | 1 |
| ship328 | 928 | 2.764 | 2.453 | 3.578 | 1 |
| ship328 | 1141 | 1.157 | 12.946 | 8.333 | 1 |
| ship328 | 1368 | 1.108 | 8.325 | 5.449 | 1 |
| ship328 | 1427 | 1.132 | 5.749 | 4.461 | 1 |

## Review of 0.3.27

Eight of ten earlier long intervals ended in the original scheduler band.
The two others both followed the first request for a wide Island, at
callback 482. All 23 unobserved IDs reached paint. Five had a successor
with multiple accumulated updates. Paint cannot establish physical scanout.

## Handoff counts including warm-up

| Run | CPU before / after | Event | Post | Fallback | Merged |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship328-old1.native | 76 / 69 | 1789 | 9 | 2 | 4 |
| ship328-new1.native | 48 / 60 | 1795 | 8 | 1 | 2 |
| ship328-event1.native | 77 / 77 | 1800 | 3 | 3 | 0 |
| ship328-queue1.native | 76 / 100 | 0 | 1802 | 0 | 2 |
| ship328-queue2.native | 93 / 100 | 0 | 1802 | 0 | 1 |
| ship328-event2.native | 100 / 70 | 1802 | 2 | 2 | 1 |
| ship328-new2.native | 66 / 72 | 1791 | 11 | 1 | 1 |
| ship328-old2.native | 79 / 79 | 1791 | 11 | 1 | 2 |
| ship328-old1.marked | 73 / 54 | 1789 | 9 | 1 | 1 |
| ship328-event1.marked | 59 / 74 | 1804 | 1 | 1 | 1 |
| ship328-queue1.marked | 79 / 91 | 0 | 1799 | 0 | 2 |
| ship328-new1.marked | 67 / 79 | 1798 | 5 | 1 | 1 |

## First wide Island transition

For every native pass, locate the first callback that requests the wide Live
panel after four seconds of dock motion. Measure the next callback interval,
the preceding draw return and first clock wake relative to that request.
All eight passes exercise the same transition. The numbers are elapsed
times, so they cannot isolate a Windows or GPU root cause.

| Pass | Next ID | Interval ms | Draw returned ms | Wake ms |
| --- | ---: | ---: | ---: | ---: |
| ship328-old1.native | 482 | 17.710 | 12.392 | 7.166 |
| ship328-new1.native | 482 | 8.355 | 6.477 | 8.325 |
| ship328-event1.native | 481 | 9.110 | 7.127 | 8.251 |
| ship328-queue1.native | 483 | 8.702 | 5.761 | 8.300 |
| ship328-queue2.native | 482 | 8.747 | 6.603 | 8.212 |
| ship328-event2.native | 481 | 8.311 | 6.308 | 8.282 |
| ship328-new2.native | 482 | 8.517 | 6.769 | 8.193 |
| ship328-old2.native | 481 | 13.375 | 10.817 | 8.346 |

The new layout stages native window thumbnails across successive compositor
callbacks and uses smaller textures for landscape tiles. The initial request
still renders the Island, navigation, titles and controls. The benchmark
includes the subsequent frames. The table below checks whether the work
has simply moved later into the transition.

| Build and pass | Peak over first 12 intervals (ms) | Late intervals |
| --- | ---: | ---: |
| ship327-new / 1 | 13.428 | 1 |
| ship327-new / 2 | 14.471 | 1 |
| ship328-old / 1 | 17.711 | 1 |
| ship328-old / 2 | 14.014 | 2 |
| ship328-new / 1 | 11.035 | 0 |
| ship328-new / 2 | 8.517 | 0 |

Both adaptive opening intervals in the new build stayed under 9 ms. None of
the first twelve intervals crossed 12.5 ms in either pass. The first wide
Island still has a missing marker (480) in the separate capture. All eleven
remaining long intervals in the two native passes ended in the previously
identified scheduler band. Peak latency was 19.468 ms. These trials cannot
prove zero stalls or delivery of every frame.


Replay with `python -X utf8 scripts/forms-timing.py` from the repository root.
