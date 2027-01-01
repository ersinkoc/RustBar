# Reminder timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 218 | 13.099 | 105.806 | 12.883 | 12.894 | 13.091 | 0.478 |
| 1 | 788 | 12.913 | 105.856 | 10.758 | 10.775 | 12.874 | 1.335 |
| 2 | 288 | 15.097 | 106.582 | 13.877 | 13.907 | 15.071 | 0.637 |
| 2 | 787 | 18.943 | 112.579 | 9.472 | 11.021 | 18.913 | 1.308 |
| 2 | 1001 | 12.916 | 117.348 | 8.758 | 8.768 | 12.901 | 1.611 |
| 2 | 1214 | 13.474 | 111.430 | 9.156 | 13.360 | 13.466 | 4.828 |
| 2 | 1427 | 13.456 | 105.278 | 13.387 | 13.403 | 13.424 | 1.478 |

All seven callbacks ended within the 100–120 ms band of a 593.75 ms
period. IDs 218, 288 and 1427 were late on first wake. The longest
interval was ID 787. The previous draw returned at 1.308 ms. The worker
woke at 9.472 ms and finished signaling at 11.021 ms. A second offer
merged before receipt at 18.913 ms. This isolates a delivery gap but
does not identify a driver or prove physical frame loss.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 294 | 108.131 | 2.519 | 3.488 | 15.253 | 1 |
| 508 | 111.097 | 8.415 | 1.609 | 7.576 | 1 |
| 792 | 106.704 | 0.946 | 6.114 | 4.385 | 1 |
| 863 | 112.625 | 11.943 | 2.234 | 13.993 | 1 |
| 934 | 99.945 | 1.135 | 11.331 | 3.292 | 1 |
| 1248 | 350.445 | 1.608 | 8.093 | 5.530 | 1 |
| 1290 | 115.454 | 1.604 | 2.065 | 8.617 | 1 |

All seven IDs reached paint. IDs 508 and 863 took over 8 ms to get
there and were followed by another paint within 2.3 ms. ID 1290 was
also followed within 2.1 ms. Each successor reported one accumulated
update. Output sampling cannot establish physical scanout.

## Draw handoff

An offer during a draw can be claimed before the UI sleeps. Skip the
kernel signal when the UI is still rendering outside its wait. Ordering
the readiness and waiter checks prevents a missed wake. A waiting UI
still receives an event. The late threshold remains 12.5 ms.

## Private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 0 | 24.227 | 16.866 |
| queue | 719 | 1 | 25.220 | 17.051 |
| event | 720 | 1 | 26.035 | 16.967 |

## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.37 adaptive | 2874 | 21 | 18 | 21.188 | 10 | 0 |
| 0.3.38 adaptive | 2877 | 17 | 16 | 17.871 | 49 | 0 |
| 0.3.38 queue | 2873 | 20 | 20 | 29.676 | 21 | 0 |
| 0.3.38 event | 2873 | 25 | 24 | 26.974 | 11 | 1 |

## Final adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 38 | 14.505 | 105.058 | 14.309 | 14.320 |
| 1 | 252 | 12.515 | 105.228 | 11.635 | 11.653 |
| 1 | 323 | 17.871 | 108.571 | 14.883 | 14.892 |
| 1 | 536 | 13.700 | 106.482 | 11.579 | 11.592 |
| 1 | 679 | 13.870 | 110.883 | 11.945 | 11.954 |
| 1 | 750 | 12.508 | 107.533 | 9.366 | 9.383 |
| 1 | 821 | 16.088 | 109.494 | 12.986 | 13.008 |
| 1 | 1390 | 15.164 | 108.267 | 15.101 | 15.114 |
| 2 | 195 | 15.489 | 108.373 | 14.474 | 14.493 |
| 2 | 266 | 13.388 | 104.270 | 13.302 | 13.318 |
| 2 | 409 | 13.583 | 108.672 | 12.290 | 12.307 |
| 2 | 653 | 17.720 | 364.964 | 8.273 | 8.288 |
| 2 | 693 | 14.035 | 109.150 | 11.621 | 11.636 |
| 2 | 764 | 17.435 | 110.520 | 15.575 | 15.582 |
| 2 | 835 | 12.793 | 103.844 | 10.559 | 10.572 |
| 2 | 978 | 13.441 | 108.627 | 13.382 | 13.396 |
| 2 | 1121 | 14.992 | 114.426 | 14.736 | 14.747 |

## First adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.946 | 8.665 | — | 1 |
| 2 | 0.907 | 8.060 | — | 1 |
| 3 | 0.834 | 8.453 | — | 1 |
| 4 | 1.015 | 7.970 | — | 1 |
| 5 | 0.671 | 8.176 | — | 1 |
| 6 | 0.562 | 8.257 | — | 1 |
| 7 | 0.477 | 8.407 | — | 1 |
| 8 | 0.518 | 8.665 | — | 1 |
| 9 | 0.836 | 8.712 | — | 1 |
| 10 | 0.990 | 7.737 | — | 1 |
| 11 | 0.642 | 8.467 | — | 1 |
| 12 | 0.769 | 8.658 | — | 1 |
| 13 | 1.011 | 8.151 | — | 1 |
| 14 | 0.870 | 8.282 | — | 1 |
| 15 | 0.789 | 8.249 | — | 1 |
| 16 | 0.738 | 8.622 | — | 1 |
| 17 | 0.981 | 8.399 | — | 1 |
| 18 | 0.876 | 8.348 | — | 1 |
| 19 | 1.063 | 8.303 | — | 1 |
| 20 | 1.056 | 8.298 | — | 1 |
| 21 | 1.024 | 8.147 | — | 1 |
| 22 | 0.852 | 8.162 | — | 1 |
| 97 | 0.996 | 11.864 | 8.023 | 1 |
| 119 | 1.002 | 8.030 | 11.315 | 1 |
| 168 | 0.577 | 11.073 | 9.209 | 1 |
| 170 | 0.780 | 2.539 | 4.063 | 1 |
| 235 | 0.910 | 8.583 | 3.274 | 1 |
| 382 | 11.111 | 1.480 | 7.725 | 1 |
| 453 | 0.820 | 13.127 | 8.425 | 1 |
| 455 | 0.766 | 7.747 | 4.418 | 1 |
| 525 | 2.184 | 1.857 | 8.111 | 1 |
| 596 | 1.241 | 10.011 | 5.406 | 1 |
| 609 | 2.157 | 7.950 | 8.183 | 1 |
| 614 | 2.280 | 8.188 | 9.632 | 1 |
| 641 | 1.691 | 8.233 | 9.639 | 1 |
| 668 | 2.240 | 2.253 | 7.140 | 1 |
| 732 | 2.466 | 8.645 | 8.439 | 1 |
| 737 | 2.105 | 7.678 | 8.278 | 1 |
| 739 | 5.296 | 4.279 | 6.916 | 1 |
| 741 | 1.893 | 7.921 | 4.266 | 1 |
| 810 | 1.214 | 3.227 | 6.761 | 1 |
| 843 | 3.255 | 7.184 | 10.298 | 1 |
| 857 | 2.178 | 8.465 | 7.636 | 1 |
| 864 | 2.212 | 8.053 | 6.793 | 1 |
| 952 | 0.805 | 11.488 | 4.328 | 1 |
| 1166 | 1.346 | 12.248 | 12.455 | 1 |
| 1308 | 1.405 | 12.914 | 7.018 | 1 |
| 1310 | 1.116 | 7.094 | 5.258 | 1 |
| 1380 | 1.600 | 6.094 | 4.315 | 1 |

## Adaptive output coverage

The retry ran in reverse version order with the reader launched before
the 650 ms settling delay. Negative offsets indicate a sample before
first paint. Unseen counts include every ID absent from the sample.

| Pass | First sample minus first paint ms | First ID | Last ID | Painted | Unseen | Unseen inside sampled range |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ship338-old1.marked | -509.129 | 1 | 1438 | 1438 | 10 | 10 |
| ship338-old2.marked | -960.762 | 1 | 1439 | 1439 | 24 | 24 |
| ship338-new1.marked | 199.995 | 23 | 1439 | 1439 | 49 | 27 |
| ship338-new2.marked | -1058.370 | 1 | 1440 | 1440 | 11 | 11 |

## Adaptive retry missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 236 | 1.011 | 10.636 | 12.046 | 1 |
| 307 | 0.689 | 9.528 | 5.801 | 1 |
| 379 | 0.800 | 4.173 | 5.854 | 1 |
| 481 | 6.498 | 6.643 | 21.056 | 1 |
| 521 | 7.960 | 3.857 | 4.853 | 1 |
| 592 | 1.323 | 11.645 | 8.592 | 2 |
| 664 | 1.317 | 10.727 | 4.276 | 1 |
| 1091 | 1.229 | 9.244 | 11.733 | 1 |
| 1162 | 1.446 | 10.308 | 15.189 | 1 |
| 1305 | 1.321 | 8.480 | 9.986 | 1 |
| 1438 | 1.447 | 7.757 | 6.563 | 1 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| ship338-event1.marked | 77 / 96 | 8.336 | 10.646 |
| ship338-event1.native | 100 / 91 | 8.331 | 12.316 |
| ship338-event2.native | 93 / 87 | 8.336 | 10.747 |
| ship338-new1.marked | 100 / 82 | 8.331 | 9.113 |
| ship338-new1.native | 84 / 100 | 8.331 | 10.025 |
| ship338-new2.marked | 97 / 77 | 8.331 | 9.763 |
| ship338-new2.native | 96 / 88 | 8.332 | 10.954 |
| ship338-old1.marked | 73 / 80 | 8.320 | 15.015 |
| ship338-old1.native | 100 / 87 | 8.329 | 15.229 |
| ship338-old2.marked | 90 / 68 | 8.313 | 11.523 |
| ship338-old2.native | 77 / 71 | 8.335 | 11.259 |
| ship338-queue1.marked | 91 / 100 | 8.325 | 9.796 |
| ship338-queue1.native | 90 / 94 | 8.333 | 8.402 |
| ship338-queue2.native | 97 / 90 | 8.334 | 29.676 |

## Event delivery

| Pass | Draw offers | Merged | Fallback |
| --- | ---: | ---: | ---: |
| ship338-event1.marked | 5 | 4 | 1 |
| ship338-event1.native | 6 | 1 | 1 |
| ship338-event2.native | 5 | 3 | 3 |
| ship338-new1.marked | 5 | 3 | 0 |
| ship338-new1.native | 0 | 3 | 0 |
| ship338-new2.marked | 2 | 2 | 0 |
| ship338-new2.native | 4 | 2 | 0 |
| ship338-old1.marked | 0 | 2 | 0 |
| ship338-old1.native | 0 | 4 | 0 |
| ship338-old2.marked | 0 | 2 | 0 |
| ship338-old2.native | 0 | 2 | 0 |
| ship338-queue1.marked | 0 | 2 | 0 |
| ship338-queue1.native | 0 | 1 | 0 |
| ship338-queue2.native | 0 | 5 | 0 |

## Interpretation

The adaptive pair used the draw handoff four times. It recorded 17 late
callbacks versus 21 on the paired baseline. Sixteen ended within the
recurring band. Nine exceeded the threshold by first wake. At ID 323
the worker woke at 14.883 ms and finished signaling at 17.825 ms.
At ID 653 in pass two signaling completed at 8.294 ms but the UI
received the event at 17.693 ms after another wake merged.

The first adaptive output sample arrived about 200 ms after first paint.
Of 49 unseen IDs, 22 precede the first sample and 27 are inside the
sampled range. On retry the reader observed ID 1 through the last ID
with 11 gaps in the new build and 24 in the old one. All 11 missing
IDs reached paint. No physical scanout claim follows from sampling.

CPU load varied and reached 100 percent. These results do not isolate
a scheduling cause or demonstrate a stable improvement over the seven
delays in the earlier archive. Both 4K monitors returned to 60 Hz.

Replay with `python -X utf8 scripts/reminders-timing.py`.
