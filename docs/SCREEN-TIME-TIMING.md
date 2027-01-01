# Screen Time timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 117 | 13.867 | 117.860 | 13.801 | 13.821 | 13.835 | 3.104 |
| 1 | 186 | 13.240 | 103.990 | 13.170 | 13.191 | 13.213 | 1.344 |
| 1 | 329 | 13.837 | 108.673 | 12.179 | 12.195 | 13.827 | 0.663 |
| 1 | 685 | 13.302 | 106.140 | 13.273 | 13.289 | 13.297 | 0.903 |
| 1 | 899 | 14.071 | 109.112 | 8.387 | 8.401 | 14.033 | 2.378 |
| 2 | 1129 | 12.641 | 105.087 | 12.591 | 12.607 | 12.622 | 1.184 |
| 2 | 1200 | 13.564 | 104.064 | 8.222 | 8.232 | 13.536 | 1.191 |
| 2 | 1414 | 13.418 | 105.930 | 13.354 | 13.388 | 13.405 | 0.756 |

IDs 117, 186, 685, 1129 and 1414 exceeded 12.5 ms by first wake.
IDs 329, 899 and 1200 received their events 1.63, 5.63 and 5.30 ms
after signaling. At 117 a previous signal completed inside the same
interval. The table pairs completion with the first wake in the interval.
The eight callbacks ended in the same 20 ms band of a 593.75 ms period.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 481 | 188.302 | 6.945 | 5.362 | 21.836 | 1 |
| 685 | 101.092 | 0.919 | 9.744 | 11.662 | 1 |
| 756 | 105.185 | 7.101 | 5.094 | 7.176 | 1 |
| 899 | 108.748 | 4.021 | 3.411 | 10.017 | 1 |
| 1326 | 98.992 | 0.738 | 11.619 | 12.913 | 1 |

All five reached paint. ID 481 coincided with the wide Island transition,
with a 21.836 ms gap in the reader. IDs 685, 756 and 899 reached paint
within the scheduler band. ID 1326 was just before it at 98.992 ms.
Each next sample reported a single update. These observations cannot
verify physical scanout or distinguish every missed read from a dropped frame.

## Scheduling change

The compositor wait worker requests the Windows Playback scheduling
profile after sustained high refresh. The UI thread does not join that
profile. The registration is released on sustained slow or failed waits
and when the worker exits. The 12.5 ms threshold is unchanged.

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue and event each recorded zero.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.32 adaptive | 2876 | 16 | 15 | 18.513 | 6 | 1 |
| 0.3.33 adaptive | 2877 | 9 | 9 | 19.529 | 9 | 0 |
| 0.3.33 queue | 2878 | 17 | 17 | 17.134 | 10 | 0 |
| 0.3.33 event | 2880 | 10 | 10 | 16.998 | 3 | 0 |

## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 391 | 13.973 | 115.469 | 8.280 | 8.284 |
| 1 | 675 | 18.691 | 111.920 | 10.489 | 10.497 |
| 1 | 1244 | 19.529 | 113.181 | 9.078 | 9.088 |
| 2 | 213 | 12.516 | 107.304 | 12.464 | 12.475 |
| 2 | 284 | 13.016 | 105.745 | 12.955 | 12.961 |
| 2 | 783 | 15.583 | 110.495 | 9.378 | 9.400 |
| 2 | 854 | 13.418 | 106.387 | 10.820 | 10.831 |
| 2 | 1139 | 16.251 | 109.299 | 14.120 | 14.140 |
| 2 | 1423 | 14.623 | 107.732 | 8.584 | 8.594 |

## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 14 | 2.588 | 6.406 | 5.051 | 1 |
| 155 | 0.514 | 12.179 | 5.039 | 1 |
| 368 | 0.448 | 8.233 | 16.972 | 1 |
| 426 | 0.666 | 8.461 | 5.142 | 1 |
| 440 | 0.805 | 10.734 | 5.016 | 1 |
| 512 | 2.220 | 6.939 | 6.349 | 1 |
| 583 | 1.186 | 3.401 | 4.680 | 1 |
| 654 | 6.856 | 3.498 | 6.686 | 1 |
| 725 | 2.022 | 12.470 | 8.556 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship333-event1.marked | 44 / 76 | 8.331 | 8.400 |
| ship333-event1.native | 46 / 57 | 8.330 | 8.837 |
| ship333-event2.native | 66 / 84 | 8.341 | 8.675 |
| ship333-new1.marked | 73 / 74 | 8.359 | 8.643 |
| ship333-new1.native | 40 / 53 | 8.336 | 8.993 |
| ship333-new2.native | 74 / 51 | 8.332 | 8.409 |
| ship333-old1.marked | 71 / 57 | 8.348 | 8.866 |
| ship333-old1.native | 79 / 34 | 8.331 | 8.379 |
| ship333-old2.native | 74 / 66 | 8.334 | 9.079 |
| ship333-queue1.marked | 68 / 48 | 8.329 | 8.395 |
| ship333-queue1.native | 55 / 65 | 8.322 | 11.477 |
| ship333-queue2.native | 69 / 65 | 8.331 | 8.909 |

## Event delivery

| Pass | Playback registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship333-event1.marked | 1 | 0 | 2 |
| ship333-event1.native | 1 | 1 | 1 |
| ship333-event2.native | 1 | 1 | 1 |
| ship333-new1.marked | 1 | 10 | 1 |
| ship333-new1.native | 1 | 3 | 0 |
| ship333-new2.native | 1 | 2 | 0 |
| ship333-old1.marked | 0 | 1 | 0 |
| ship333-old1.native | 0 | 3 | 0 |
| ship333-old2.native | 0 | 0 | 0 |
| ship333-queue1.marked | 1 | 3 | 0 |
| ship333-queue1.native | 1 | 2 | 0 |
| ship333-queue2.native | 1 | 1 | 0 |

## Interpretation

All nine adaptive delays ended inside the original scheduler band.
Only 284 and 1139 exceeded the threshold by first wake. In pass one
ID 675 waited 8.155 ms between signal and receipt. At 1244 the signal
completed at 9.091 ms and the UI received it at 19.503 ms. Both intervals
included a retained event and another compositor wake. The peak and
unseen count increased even though the paired late count fell. Neither
wide Island opening exceeded the limit in its first 12 intervals.
All nine missing markers reached paint. IDs 14, 512, 583 and 654 did so
inside the band. Each successor had a single accumulated update.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/screen-time-timing.py`.
