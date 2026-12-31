# Shelf release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous session 0.3.22 | 2878 | 8 | 8 | 20.149 | 4 |
| 0.3.22 queue | 2875 | 11 | 11 | 23.834 | 7 |
| 0.3.23 queue | 2877 | 8 | 7 | 17.360 | 4 |
| 0.3.23 event | 2879 | 7 | 7 | 18.145 | 8 |

## Default queue intervals

| Session | Pass | ID | Interval ms | Phase ms |
| --- | ---: | ---: | ---: | ---: |
| ship322 | 1 | 1058 | 13.332 | 107.946 |
| ship322 | 1 | 1129 | 13.138 | 105.725 |
| ship322 | 1 | 1414 | 17.048 | 109.820 |
| ship322 | 2 | 669 | 12.945 | 114.189 |
| ship322 | 2 | 882 | 16.478 | 111.192 |
| ship322 | 2 | 1166 | 12.535 | 107.734 |
| ship322 | 2 | 1237 | 20.149 | 112.942 |
| ship322 | 2 | 1309 | 13.909 | 113.128 |
| ship323 | 1 | 279 | 12.813 | 107.401 |
| ship323 | 1 | 334 | 13.366 | 566.465 |
| ship323 | 1 | 350 | 16.488 | 108.785 |
| ship323 | 1 | 919 | 16.241 | 108.638 |
| ship323 | 1 | 990 | 13.008 | 111.687 |
| ship323 | 1 | 1132 | 17.360 | 111.933 |
| ship323 | 1 | 1416 | 12.933 | 107.670 |
| ship323 | 2 | 34 | 14.267 | 106.520 |

## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |
| ship322 | 406 | 0.755 | 4.539 | 12.300 | 1 |
| ship322 | 482 | 1.921 | 2.658 | 9.452 | 1 |
| ship322 | 619 | 9.238 | 5.016 | 2.902 | 1 |
| ship322 | 1332 | 2.385 | 2.140 | 10.427 | 1 |
| ship323 | 288 | 0.927 | 1.560 | 3.739 | 1 |
| ship323 | 481 | 5.746 | 5.385 | 8.269 | 1 |
| ship323 | 502 | 1.613 | 2.402 | 10.037 | 1 |
| ship323 | 1072 | 1.214 | 2.770 | 13.184 | 1 |
