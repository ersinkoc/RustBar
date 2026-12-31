# Quota panel release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.24 | 2874 | 10 | 10 | 20.101 | 6 |
| 0.3.24 queue | 2874 | 17 | 14 | 22.765 | 6 |
| 0.3.25 queue | 2879 | 9 | 9 | 19.079 | 5 |
| 0.3.25 event | 2879 | 7 | 6 | 22.777 | 5 |

## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship324 | 1 | 10 | 16.948 | 111.622 | 12.016 | 0.045 | 1.981 | 1 |
| ship324 | 1 | 579 | 16.646 | 111.628 | 9.566 | 3.301 | 1.281 | 1 |
| ship324 | 2 | 6 | 18.873 | 113.612 | 11.479 | 6.841 | 0.412 | 0 |
| ship324 | 2 | 76 | 17.086 | 109.771 | 10.127 | 4.680 | 2.139 | 1 |
| ship324 | 2 | 289 | 15.917 | 110.760 | 15.801 | 0.008 | 0.073 | 0 |
| ship324 | 2 | 360 | 15.534 | 108.348 | 12.351 | 3.073 | 0.031 | 0 |
| ship324 | 2 | 503 | 16.652 | 113.630 | 16.599 | 0.016 | 0.013 | 0 |
| ship324 | 2 | 787 | 16.252 | 113.392 | 11.516 | 1.908 | 2.732 | 0 |
| ship324 | 2 | 1000 | 20.101 | 111.014 | 17.922 | 0.087 | 0.120 | 0 |
| ship324 | 2 | 1427 | 13.360 | 108.586 | 13.267 | 0.014 | 0.041 | 0 |
| ship325 | 1 | 195 | 14.934 | 106.361 | 12.629 | 1.869 | 0.369 | 0 |
| ship325 | 1 | 765 | 15.123 | 107.218 | 10.937 | 0.018 | 0.049 | 0 |
| ship325 | 1 | 836 | 13.753 | 104.113 | 7.416 | 0.019 | 0.212 | 0 |
| ship325 | 1 | 1335 | 14.735 | 106.536 | 8.2 | 6.341 | 0.069 | 0 |
| ship325 | 2 | 39 | 15.048 | 108.626 | 9.905 | 5.053 | 0.039 | 0 |
| ship325 | 2 | 538 | 13.750 | 109.558 | 8.288 | 4.696 | 0.408 | 0 |
| ship325 | 2 | 823 | 14.466 | 110.341 | 8.259 | 4.110 | 0.515 | 0 |
| ship325 | 2 | 894 | 15.306 | 109.450 | 9.147 | 5.527 | 0.488 | 0 |
| ship325 | 2 | 1108 | 19.079 | 115.092 | 10.55 | 4.107 | 1.593 | 1 |

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship324 | 76 | 0.732 | 3.648 | 15.309 | 1 |
| ship324 | 289 | 0.868 | 14.986 | 15.307 | 2 |
| ship324 | 480 | 7.955 | 4.693 | 8.998 | 1 |
| ship324 | 789 | 3.791 | 1.787 | 9.018 | 1 |
| ship324 | 931 | 1.171 | 6.394 | 2.982 | 1 |
| ship324 | 1145 | 2.365 | 1.684 | 7.303 | 1 |
| ship325 | 481 | 6.813 | 4.812 | 7.247 | 1 |
| ship325 | 775 | 6.080 | 3.794 | 9.240 | 1 |
| ship325 | 844 | 1.452 | 10.582 | 9.797 | 1 |
| ship325 | 916 | 4.764 | 9.043 | 17.888 | 1 |
| ship325 | 987 | 7.934 | 1.476 | 9.777 | 1 |

## Where the ten previous delays occurred

At IDs 289, 503, 1000 and 1427, the clock thread woke after the 12.5 ms
threshold. At IDs 579, 6, 76 and 360 the post took at least 3 ms. ID 787
spent 2.732 ms waiting in the queue. The first interval at ID 10 already
spent 12.016 ms waiting for a wake and merged another tick. All ten ended
in the same scheduling band. No single application change can be credited
with eliminating a system scheduling gap on this evidence.

All six missing IDs reached paint. IDs 76, 789 and 1145 had another paint
within half a refresh period. The first successor of ID 289 accumulated two
updates. ID 480 took 7.955 ms to reach paint. ID 931 had only 2.982 ms
between the captured neighbors. None of these facts proves physical scanout.

## Current release

Six of nine delays (1335, 39, 538, 823, 894 and 1108) spent more than
4 ms posting a message. IDs 765 and 836 spent more than 4 ms between
dequeue and dispatch. The first wake at 195 arrived after the threshold.
In the marked run three missing IDs reached paint more than 6 ms after
their callback. Each next captured sample reported one update. The early
path was exercised once across both native passes, so the difference
between versions cannot be attributed to it. The comparison used the
visual build before the local Claude cache fallback was added. All
provider readers were disabled during timing.

## Early delivery

A foreground task can start while the compositor is still posting a tick.
The single-window queue now rechecks the pending flag after an empty filtered
peek. It uses the same atomic claim as a queued dispatch. It does not create
extra ticks. The event option is unchanged. The visual probe uses synthetic
motion without polling provider accounts.

- ship325-new1.native recorded 0 early dispatch attempts.
- ship325-new2.native recorded 1 early dispatch attempts.
- ship325-new1.marked recorded 1 early dispatch attempts.

Replay with `python -X utf8 scripts/quota-timing.py` from the repository root.
