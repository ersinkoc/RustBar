# Desktop tools and compositor handoff

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.28 adaptive | 2879 | 11 | 11 | 19.468 | 9 |
| 0.3.28 adaptive | 2879 | 16 | 15 | 18.785 | 14 |
| 0.3.29 adaptive | 2879 | 13 | 13 | 17.621 | 26 |
| 0.3.29 queue | 2875 | 15 | 15 | 20.075 | 5 |
| 0.3.29 event | 2877 | 15 | 15 | 18.333 | 26 |

## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Signal to receipt ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship328 | 1 | 55 | 13.892 | 107.701 | 10.651 | 1.740 | — | — | 0.003 | 0 |
| ship328 | 1 | 126 | 13.812 | 105.443 | 12.256 | — | — | — | 0.005 | 0 |
| ship328 | 1 | 340 | 16.363 | 110.164 | 8.771 | 4.055 | — | — | 0.007 | 0 |
| ship328 | 1 | 411 | 15.305 | 107.093 | 9.807 | 5.459 | — | — | 0.004 | 0 |
| ship328 | 1 | 910 | 15.897 | 109.898 | 8.262 | 7.588 | — | — | 0.005 | 0 |
| ship328 | 1 | 981 | 13.850 | 105.804 | 12.191 | 0.020 | — | — | 0.003 | 0 |
| ship328 | 2 | 537 | 14.902 | 108.457 | 11.106 | 3.737 | — | — | 0.005 | 0 |
| ship328 | 2 | 893 | 12.620 | 104.187 | 12.564 | 0.013 | — | — | 0.003 | 0 |
| ship328 | 2 | 1107 | 13.145 | 106.901 | 13.027 | 0.035 | — | — | 0.008 | 0 |
| ship328 | 2 | 1178 | 19.468 | 111.281 | 12.038 | — | 0.468 | 0.261 | 0.006 | 0 |
| ship328 | 2 | 1320 | 16.382 | 112.333 | 13.502 | 2.815 | — | — | 0.006 | 0 |
| ship329 | 1 | 204 | 14.211 | 107.397 | 12.47 | 0.018 | — | — | 0.005 | 0 |
| ship329 | 1 | 774 | 14.167 | 107.781 | 14.079 | 0.027 | — | — | 0.004 | 0 |
| ship329 | 1 | 845 | 15.477 | 106.816 | 15.044 | 0.344 | — | — | 0.003 | 0 |
| ship329 | 1 | 917 | 14.249 | 111.841 | 8.308 | — | 0.017 | 5.891 | 0.006 | 0 |
| ship329 | 1 | 1130 | 13.864 | 105.287 | 13.823 | 0.011 | — | — | 0.001 | 0 |
| ship329 | 2 | 121 | 14.565 | 107.533 | 12.327 | 2.159 | — | — | 0.006 | 0 |
| ship329 | 2 | 193 | 12.881 | 112.120 | 10.149 | 0.620 | — | — | 0.038 | 0 |
| ship329 | 2 | 335 | 13.963 | 109.018 | 13.764 | 0.164 | — | — | 0.002 | 0 |
| ship329 | 2 | 477 | 14.295 | 105.245 | 9.965 | — | — | — | 0.003 | 0 |
| ship329 | 2 | 905 | 13.063 | 108.371 | 9.666 | 3.357 | — | — | 0.004 | 0 |
| ship329 | 2 | 976 | 14.623 | 107.869 | 12.887 | 1.694 | — | — | 0.002 | 0 |
| ship329 | 2 | 1047 | 14.732 | 105.882 | 14.429 | 0.078 | — | — | 0.003 | 0 |
| ship329 | 2 | 1261 | 17.621 | 110.953 | 15.354 | 0.381 | — | — | 0.004 | 0 |

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship328 | 480 | 6.555 | 4.613 | 20.217 | 1 |
| ship328 | 513 | 2.161 | 8.110 | 7.574 | 1 |
| ship328 | 643 | 5.677 | 5.541 | 11.788 | 1 |
| ship328 | 645 | 1.682 | 9.155 | 6.657 | 1 |
| ship328 | 857 | 1.816 | 11.023 | 8.118 | 1 |
| ship328 | 928 | 2.764 | 2.453 | 3.578 | 1 |
| ship328 | 1141 | 1.157 | 12.946 | 8.333 | 1 |
| ship328 | 1368 | 1.108 | 8.325 | 5.449 | 1 |
| ship328 | 1427 | 1.132 | 5.749 | 4.461 | 1 |
| ship329 | 55 | 0.702 | 8.345 | 15.434 | 2 |
| ship329 | 71 | 1.129 | 1.231 | 8.134 | 1 |
| ship329 | 253 | 0.495 | 8.310 | 17.073 | 2 |
| ship329 | 427 | 5.113 | 4.346 | 2.098 | 1 |
| ship329 | 433 | 0.919 | 8.396 | 16.826 | 2 |
| ship329 | 498 | 6.045 | 9.398 | 7.357 | 1 |
| ship329 | 558 | 1.539 | 8.640 | 14.639 | 2 |
| ship329 | 570 | 1.926 | 2.112 | 9.183 | 1 |
| ship329 | 783 | 1.615 | 12.776 | 9.928 | 2 |
| ship329 | 842 | 1.345 | 9.625 | 18.931 | 2 |
| ship329 | 845 | 1.823 | 9.457 | 13.781 | 2 |
| ship329 | 855 | 2.956 | 3.096 | 17.853 | 2 |
| ship329 | 856 | 2.047 | 8.077 | 17.853 | 2 |
| ship329 | 926 | 1.984 | 2.272 | 15.089 | 1 |
| ship329 | 943 | 1.748 | 8.564 | 12.293 | 2 |
| ship329 | 1100 | 1.275 | 8.341 | 15.768 | 2 |
| ship329 | 1139 | 1.287 | 10.980 | 8.737 | 1 |
| ship329 | 1145 | 1.428 | 7.962 | 14.972 | 2 |
| ship329 | 1185 | 1.071 | 8.421 | 5.609 | 1 |
| ship329 | 1206 | 0.829 | 8.715 | 16.232 | 2 |
| ship329 | 1211 | 3.866 | 7.027 | 5.825 | 1 |
| ship329 | 1317 | 1.284 | 8.296 | 17.339 | 2 |
| ship329 | 1347 | 1.569 | 8.696 | 17.009 | 2 |
| ship329 | 1349 | 1.637 | 7.875 | 16.418 | 2 |
| ship329 | 1352 | 1.640 | 11.873 | 14.117 | 2 |
| ship329 | 1379 | 1.552 | 8.332 | 16.482 | 2 |

## Review of the previous release

All eleven late intervals ended in the previously observed 100–120 ms
scheduler band. In pass two, IDs 893, 1107 and 1320 crossed the limit
before the clock worker woke. In pass one, signal completion preceded UI
receipt by more than 4 ms at 340, 411 and 910. These are elapsed times,
including scheduling. The 19.468 ms peak at 1178 transferred a signal to
the queue after a second compositor wake. The new implementation gives
a waiting consumer one more tick to claim a delivered event. A busy
consumer still uses the normal fallback. No sample is rescheduled.

The nine earlier missing markers all reached paint. The first wide Island
request was ID 480, with 6.555 ms between callback and paint. The surrounding
output samples were 20.217 ms apart. ID 928 had a successor paint in
2.453 ms. Every first successor observation reported one accumulated
update. This does not distinguish a missed capture from a missed presentation.

## Handoff counts including warm-up

| Run | CPU before / after | Event | Post | Fallback | Retained | Merged |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship329-old1.native | 74 / 73 | 1793 | 9 | 0 | 0 | 2 |
| ship329-new1.native | 73 / 52 | 1794 | 7 | 0 | 0 | 2 |
| ship329-event1.native | 51 / 60 | 1800 | 0 | 0 | 1 | 3 |
| ship329-queue1.native | 51 / 63 | 0 | 1801 | 0 | 0 | 3 |
| ship329-queue2.native | 57 / 97 | 0 | 1797 | 0 | 0 | 4 |
| ship329-event2.native | 97 / 69 | 1802 | 1 | 1 | 1 | 1 |
| ship329-new2.native | 79 / 94 | 1795 | 6 | 0 | 0 | 2 |
| ship329-old2.native | 85 / 74 | 1791 | 9 | 0 | 0 | 2 |
| ship329-old1.marked | 65 / 45 | 1795 | 8 | 0 | 0 | 3 |
| ship329-event1.marked | 79 / 34 | 1803 | 1 | 1 | 0 | 1 |
| ship329-queue1.marked | 62 / 49 | 0 | 1800 | 0 | 0 | 4 |
| ship329-new1.marked | 54 / 64 | 1798 | 4 | 0 | 0 | 1 |

## First wide Island transition

For every native pass, locate the first callback that requests the wide Live
panel after four seconds of dock motion. Measure the next callback interval,
the preceding draw return and first clock wake relative to that request.
All eight passes exercise the same transition. The numbers are elapsed
times, so they cannot isolate a Windows or GPU root cause.

| Pass | Next ID | Interval ms | Draw returned ms | Wake ms |
| --- | ---: | ---: | ---: | ---: |
| ship329-old1.native | 482 | 8.307 | 5.577 | 8.266 |
| ship329-new1.native | 482 | 8.314 | 5.682 | 8.286 |
| ship329-event1.native | 481 | 9.376 | 7.785 | 8.257 |
| ship329-queue1.native | 482 | 8.298 | 6.854 | 8.236 |
| ship329-queue2.native | 481 | 10.197 | 8.122 | 8.232 |
| ship329-event2.native | 482 | 8.572 | 7.014 | 8.109 |
| ship329-new2.native | 482 | 8.537 | 6.769 | 8.339 |
| ship329-old2.native | 482 | 10.116 | 7.668 | 8.282 |

The new layout stages native window thumbnails across successive compositor
callbacks and uses smaller textures for landscape tiles. The initial request
still renders the Island, navigation, titles and controls. The benchmark
includes the subsequent frames. The table below checks whether the work
has simply moved later into the transition.

| Build and pass | Peak over first 12 intervals (ms) | Late intervals |
| --- | ---: | ---: |
| ship328-new / 1 | 11.035 | 0 |
| ship328-new / 2 | 8.517 | 0 |
| ship329-old / 1 | 8.542 | 0 |
| ship329-old / 2 | 10.116 | 0 |
| ship329-new / 1 | 9.991 | 0 |
| ship329-new / 2 | 9.600 | 0 |

## Current results

In the two adaptive runs the worker woke after 12.5 ms in seven of the
thirteen long intervals. All thirteen ended in the original scheduler band.
The new grace period did not trigger during either adaptive run. The lower
late count in this session cannot be attributed to that change.

The adaptive marked pass had more unseen IDs than the queue-only pass.
An accumulated count above one can mean several changes arrived between
reads. It does not show that a particular frame was ever visible.

- new had 26 unseen IDs, of which 18 had a successor with multiple updates.
- queue had 5 unseen IDs, of which 1 had a successor with multiple updates.
- event had 26 unseen IDs, of which 9 had a successor with multiple updates.

Replay with `python -X utf8 scripts/desktop-timing.py` from the repository root.
