# Adaptive clock and 120 Hz delivery

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.26 | 2873 | 17 | 15 | 28.209 | 19 |
| 0.3.26 queue | 2875 | 27 | 22 | 18.839 | 7 |
| 0.3.27 adaptive | 2880 | 10 | 8 | 16.185 | 23 |
| 0.3.27 queue | 2876 | 17 | 15 | 19.155 | 17 |
| 0.3.27 event | 2875 | 18 | 15 | 23.787 | 9 |

## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship326 | 1 | 452 | 15.009 | 107.200 | 8.812 | 6.083 | 0.052 | 0.007 | 0 |
| ship326 | 1 | 482 | 15.236 | 357.591 | 8.189 | 0.084 | 6.934 | 0.003 | 0 |
| ship326 | 1 | 523 | 28.209 | 118.409 | 8.182 | 18.399 | 1.589 | 0.006 | 0 |
| ship326 | 1 | 664 | 13.714 | 108.093 | 12.546 | 0.244 | 0.887 | 0.005 | 0 |
| ship326 | 1 | 735 | 14.070 | 106.378 | 13.933 | 0.021 | 0.055 | 0.008 | 0 |
| ship326 | 1 | 949 | 13.384 | 107.913 | 13.276 | 0.022 | 0.039 | 0.005 | 0 |
| ship326 | 1 | 1020 | 20.060 | 112.957 | 8.214 | 6.833 | 4.972 | 0.008 | 1 |
| ship326 | 1 | 1090 | 15.505 | 105.852 | 8.253 | 7.063 | 0.130 | 0.007 | 0 |
| ship326 | 1 | 1304 | 13.665 | 106.089 | 11.944 | 0.162 | 1.538 | 0.002 | 0 |
| ship326 | 2 | 233 | 21.814 | 114.074 | 15.067 | 4.847 | 1.863 | 0.004 | 0 |
| ship326 | 2 | 446 | 13.750 | 108.315 | 9.66 | 3.191 | 0.834 | 0.030 | 0 |
| ship326 | 2 | 481 | 15.050 | 403.850 | 5.635 | 0.282 | 9.110 | 0.002 | 1 |
| ship326 | 2 | 944 | 15.198 | 111.947 | 9.963 | 1.563 | 3.607 | 0.007 | 0 |
| ship326 | 2 | 1015 | 20.350 | 115.025 | 10.829 | 1.500 | 7.977 | 0.007 | 1 |
| ship326 | 2 | 1085 | 16.117 | 108.716 | 11.198 | 4.697 | 0.186 | 0.005 | 0 |
| ship326 | 2 | 1298 | 13.448 | 108.248 | 13.329 | 0.040 | 0.021 | 0.006 | 0 |
| ship326 | 2 | 1369 | 15.584 | 108.383 | 11.528 | 1.844 | 2.161 | 0.006 | 0 |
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

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship326 | 18 | 1.340 | 7.909 | 14.975 | 1 |
| ship326 | 20 | 1.485 | 7.225 | 10.662 | 1 |
| ship326 | 25 | 0.701 | 13.090 | 15.107 | 1 |
| ship326 | 27 | 1.004 | 8.836 | 7.302 | 1 |
| ship326 | 60 | 1.122 | 9.010 | 7.413 | 1 |
| ship326 | 168 | 1.383 | 2.142 | 2.895 | 1 |
| ship326 | 317 | 1.752 | 7.494 | 3.667 | 1 |
| ship326 | 479 | 7.223 | 6.151 | 5.883 | 1 |
| ship326 | 494 | 3.178 | 7.509 | 8.469 | 1 |
| ship326 | 501 | 2.690 | 6.989 | 8.357 | 1 |
| ship326 | 523 | 5.393 | 5.709 | 12.902 | 1 |
| ship326 | 664 | 2.080 | 14.005 | 5.066 | 1 |
| ship326 | 666 | 1.868 | 5.931 | 9.652 | 1 |
| ship326 | 806 | 0.952 | 8.861 | 4.411 | 1 |
| ship326 | 923 | 1.399 | 1.374 | 12.088 | 1 |
| ship326 | 986 | 1.752 | 9.608 | 6.666 | 1 |
| ship326 | 1163 | 1.876 | 1.795 | 7.377 | 1 |
| ship326 | 1198 | 6.777 | 3.354 | 18.983 | 1 |
| ship326 | 1376 | 2.264 | 3.957 | 8.106 | 1 |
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

## Review of 0.3.26

Fifteen of the seventeen earlier late arrivals ended in the 100–120 ms
scheduler band. In pass one, posting callback 523 took 18.399 ms. Two
separate delays outside the band (482 and 481) spent 6.934 and 9.110 ms
in the Windows queue. Dispatch after retrieval took at most 0.030 ms
in the 17 cases. The new path uses the event only while the UI advertises
an active wait. Busy UI threads and additional windows use queued delivery.
The previous version and the forced queue control use normal queue delivery.

All nineteen missing IDs reached paint. A second paint followed 168,
923, 1163, 1198 and 1376 in less than half a refresh. IDs 479 and 1198
took over 6 ms to reach paint. The successor samples all reported one
accumulated update. These categories overlap. This is insufficient to
separate compositor loss from missed observations.

## Handoff counts including warm-up

| Run | CPU before / after | Event | Post | Fallback | Merged |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship327-old1.native | 73 / 76 | 0 | 1801 | 0 | 6 |
| ship327-new1.native | 85 / 71 | 1794 | 9 | 0 | 4 |
| ship327-event1.native | 79 / 65 | 1798 | 3 | 3 | 0 |
| ship327-queue1.native | 83 / 74 | 0 | 1799 | 0 | 4 |
| ship327-queue2.native | 93 / 87 | 0 | 1799 | 0 | 3 |
| ship327-event2.native | 94 / 76 | 1799 | 2 | 2 | 2 |
| ship327-new2.native | 68 / 67 | 1790 | 10 | 1 | 1 |
| ship327-old2.native | 51 / 29 | 0 | 1802 | 0 | 3 |
| ship327-old1.marked | 49 / 29 | 0 | 1803 | 0 | 1 |
| ship327-event1.marked | 37 / 71 | 1801 | 2 | 2 | 1 |
| ship327-queue1.marked | 82 / 93 | 0 | 1799 | 0 | 2 |
| ship327-new1.marked | 90 / 73 | 1786 | 13 | 4 | 2 |

## First wide Island transition

For every native pass, locate the first callback that requests the wide Live
panel after four seconds of dock motion. Measure the next callback interval,
the preceding draw return and first clock wake relative to that request.
This transition is reproduced in all eight passes. The numbers are elapsed
times, so they cannot isolate a Windows or GPU root cause.

| Pass | Next ID | Interval ms | Draw returned ms | Wake ms |
| --- | ---: | ---: | ---: | ---: |
| ship327-old1.native | 481 | 13.520 | 9.132 | 8.212 |
| ship327-new1.native | 482 | 13.428 | 11.460 | 8.283 |
| ship327-event1.native | 480 | 13.593 | 10.242 | 8.164 |
| ship327-queue1.native | 481 | 15.067 | 12.174 | 8.283 |
| ship327-queue2.native | 481 | 13.217 | 10.688 | 8.370 |
| ship327-event2.native | 482 | 13.627 | 11.878 | 8.340 |
| ship327-new2.native | 482 | 14.470 | 11.515 | 8.268 |
| ship327-old2.native | 482 | 14.552 | 12.342 | 8.237 |

The adaptive path had ten intervals above the threshold. Eight ended in the
original scheduling band. The two outside the band occurred at the first
wide Island transition in both runs. The clock woke near 8.3 ms and the
previous draw returned after 11.4 ms in each case. The adaptive path had
the lowest native peak and late count, and the most unseen output IDs in
the separate marked comparison. Five of its 23 unseen IDs had a successor
observation with multiple accumulated updates. Different CPU loads preclude
attributing all changes to the handoff.


Replay with `python -X utf8 scripts/designs-timing.py` from the repository root.
