# Developer insights release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.25 | 2879 | 9 | 9 | 19.079 | 5 |
| 0.3.25 queue | 2874 | 26 | 20 | 20.522 | 14 |
| 0.3.26 queue | 2873 | 17 | 15 | 28.209 | 19 |
| 0.3.26 event | 2869 | 14 | 10 | 67.297 | 33 |

## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship325 | 1 | 195 | 14.934 | 106.361 | 12.629 | 1.869 | 0.369 | 0.022 | 0 |
| ship325 | 1 | 765 | 15.123 | 107.218 | 10.937 | 0.018 | 0.049 | 4.088 | 0 |
| ship325 | 1 | 836 | 13.753 | 104.113 | 7.416 | 0.019 | 0.212 | 6.051 | 0 |
| ship325 | 1 | 1335 | 14.735 | 106.536 | 8.2 | 6.341 | 0.069 | 0.093 | 0 |
| ship325 | 2 | 39 | 15.048 | 108.626 | 9.905 | 5.053 | 0.039 | 0.021 | 0 |
| ship325 | 2 | 538 | 13.750 | 109.558 | 8.288 | 4.696 | 0.408 | 0.320 | 0 |
| ship325 | 2 | 823 | 14.466 | 110.341 | 8.259 | 4.110 | 0.515 | 1.542 | 0 |
| ship325 | 2 | 894 | 15.306 | 109.450 | 9.147 | 5.527 | 0.488 | 0.096 | 0 |
| ship325 | 2 | 1108 | 19.079 | 115.092 | 10.55 | 4.107 | 1.593 | 2.790 | 1 |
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

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship325 | 481 | 6.813 | 4.812 | 7.247 | 1 |
| ship325 | 775 | 6.080 | 3.794 | 9.240 | 1 |
| ship325 | 844 | 1.452 | 10.582 | 9.797 | 1 |
| ship325 | 916 | 4.764 | 9.043 | 17.888 | 1 |
| ship325 | 987 | 7.934 | 1.476 | 9.777 | 1 |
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

## The nine previous delays

IDs 1335, 39, 538, 823, 894 and 1108 spent over 4 ms posting the
clock message. IDs 765 and 836 spent 4.09 and 6.05 ms respectively
between retrieval and dispatch. For ID 195 the clock woke after 12.5 ms.
The new delivery path targets the retrieval-to-dispatch interval.
It cannot recover time spent waiting for the clock or posting a message.

All five previous unobserved IDs reached paint. IDs 481, 775 and 987
took over 6 ms to reach paint. Another paint followed 775 and 987 in
less than half a refresh period. For 844 and 916, the next paint was
more than 9 ms later. No successor reported multiple accumulated updates.
Neither stage proves delivery to a physical panel.

## Delivery audit

The new path dispatches validated ticks on the UI thread after resolving a
registered GPUI window. It retains the pending bit and does not synthesize
sample timestamps. The probe does not query repositories or services.
CPU percentages bracket each run. Counts refer to actual dispatch attempts.

| Run | CPU before / after | Direct | Dispatch | Merged |
| --- | ---: | ---: | ---: | ---: |
| ship326-old1.native | 70 / 60 | 0 | 1800 | 3 |
| ship326-new1.native | 57 / 54 | 1802 | 1801 | 3 |
| ship326-event1.native | 65 / 65 | 1802 | 1803 | 2 |
| ship326-event2.native | 62 / 80 | 1792 | 1793 | 7 |
| ship326-new2.native | 74 / 91 | 1800 | 1798 | 4 |
| ship326-old2.native | 70 / 82 | 0 | 1802 | 2 |
| ship326-old1.marked | 84 / 56 | 0 | 1798 | 2 |
| ship326-event1.marked | 71 / 87 | 1798 | 1799 | 3 |
| ship326-new1.marked | 76 / 82 | 1798 | 1798 | 5 |

## Long intervals in this session

For the default queue, callback 523 in pass one took 28.209 ms. The signal
thread woke at 8.182 ms and spent 18.399 ms inside the posting interval.
The UI retrieved the message another 1.589 ms later. Dispatch then took
0.006 ms. Across all 17 default outliers the largest measured interval
between retrieval and dispatch was 0.030 ms. This leaves wake, posting
and queue delays unresolved. The older build recorded 26 late callbacks
in the same session and had fewer unobserved markers in its separate run.

On the optional event path, pass two callback 547 reached 67.297 ms.
Its first signal completed at 8.31 ms. Fallback started at 16.57 ms,
posting completed at 24.46 ms and retrieval occurred at 67.28 ms.
Five further ticks merged. Callback 482 in that pass also exceeded
25 ms, with the previous draw returning after 20.96 ms. These are elapsed
intervals. They do not identify which process or driver caused a delay.
The standard queue remains the default.


Replay with `python -X utf8 scripts/insights-timing.py` from the repository root.
