# Dock ticker release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.23 | 2877 | 8 | 7 | 17.360 | 4 |
| 0.3.23 queue | 2877 | 9 | 9 | 20.061 | 4 |
| 0.3.24 queue | 2874 | 10 | 10 | 20.101 | 6 |
| 0.3.24 event | 2877 | 12 | 11 | 18.943 | 12 |

## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ship323 | 1 | 279 | 12.813 | 107.401 | 9.462 | 3.257 | 0.037 | 0 |
| ship323 | 1 | 334 | 13.366 | 566.465 | 7.871 | 2.990 | 2.425 | 0 |
| ship323 | 1 | 350 | 16.488 | 108.785 | 12.249 | 4.090 | 0.073 | 0 |
| ship323 | 1 | 919 | 16.241 | 108.638 | 15.57 | 0.267 | 0.288 | 0 |
| ship323 | 1 | 990 | 13.008 | 111.687 | 10.068 | 1.432 | 1.464 | 0 |
| ship323 | 1 | 1132 | 17.360 | 111.933 | 11.116 | 1.743 | 4.373 | 1 |
| ship323 | 1 | 1416 | 12.933 | 107.670 | 8.17 | 0.011 | 4.714 | 0 |
| ship323 | 2 | 34 | 14.267 | 106.520 | 14.06 | 0.140 | 0.014 | 0 |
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

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship323 | 288 | 0.927 | 1.560 | 3.739 | 1 |
| ship323 | 481 | 5.746 | 5.385 | 8.269 | 1 |
| ship323 | 502 | 1.613 | 2.402 | 10.037 | 1 |
| ship323 | 1072 | 1.214 | 2.770 | 13.184 | 1 |
| ship324 | 76 | 0.732 | 3.648 | 15.309 | 1 |
| ship324 | 289 | 0.868 | 14.986 | 15.307 | 2 |
| ship324 | 480 | 7.955 | 4.693 | 8.998 | 1 |
| ship324 | 789 | 3.791 | 1.787 | 9.018 | 1 |
| ship324 | 931 | 1.171 | 6.394 | 2.982 | 1 |
| ship324 | 1145 | 2.365 | 1.684 | 7.303 | 1 |

## Findings from the previous release

The first clock wake arrived more than 12.5 ms after the preceding callback for
IDs 919 and 34. Posting took at least 2 ms for 279, 334 and 350. Queue retrieval
took at least 2 ms for 334, 1132 and 1416. ID 1132 merged a second tick. For 990
the first wake at 10.07 ms left less than 2.5 ms for delivery. These observations
describe delays at multiple stages and do not identify a single driver.

All four earlier missing markers reached paint. A successor followed IDs 288,
502 and 1072 in less than half of one 120 Hz period. ID 481 reached paint
after 5.746 ms and the next paint followed in 5.385 ms. Each successor sample
reported one update. No earlier ID can be certified as physically displayed.

The optional event path can now claim a signaled frame before one queued
foreground batch. The standard path remains the default. The probe animates
the dock without access to personal notifications. Reproduce the tables with
`python -X utf8 scripts/ticker-timing.py` from the repository root.
