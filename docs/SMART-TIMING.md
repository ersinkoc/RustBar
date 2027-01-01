# Smart performance timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 105 | 13.966 | 105.708 | 12.182 | 13.923 | 13.940 | 0.913 |
| 1 | 248 | 14.195 | 109.809 | 8.806 | 14.138 | 14.173 | 0.352 |
| 1 | 320 | 13.352 | 115.265 | 12.484 | 12.502 | 13.330 | 4.637 |
| 2 | 82 | 12.680 | 107.809 | 11.590 | 12.621 | 12.637 | 0.791 |
| 2 | 153 | 15.141 | 108.211 | 13.779 | — | 15.128 | 0.699 |
| 2 | 224 | 13.012 | 103.972 | 12.983 | 12.992 | 12.998 | 0.523 |
| 2 | 509 | 12.752 | 103.805 | 10.531 | — | 12.719 | 2.150 |
| 2 | 794 | 15.469 | 106.583 | 8.323 | 8.329 | 15.463 | 0.877 |
| 2 | 1008 | 12.691 | 105.984 | 12.626 | 12.637 | 12.663 | 2.010 |
| 2 | 1079 | 12.871 | 104.090 | 12.774 | 12.796 | 12.846 | 0.781 |
| 2 | 1222 | 19.509 | 115.041 | 10.079 | 10.099 | 19.459 | 1.331 |
| 2 | 1435 | 16.893 | 114.532 | 16.822 | 16.850 | 16.864 | 6.258 |

All twelve intervals ended in the 100–120 ms band of a 593.75 ms
period. Five were late on first wake. In pass one at ID 248 the
worker woke at 8.806 ms and finished signaling at 14.138 ms.
In pass two at ID 794 signaling completed at 8.329 ms but receipt
followed at 15.463 ms. At ID 1222 another wake merged before receipt
at 19.459 ms. A dash indicates a missing stamp within the interval.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| 133 | 99.589 | 0.676 | 10.217 | 3.856 | 1 |
| 205 | 111.702 | 0.704 | 2.579 | 4.012 | 1 |
| 333 | 579.076 | 0.957 | 8.056 | 4.126 | 1 |
| 347 | 107.121 | 0.434 | 4.638 | 3.628 | 1 |
| 419 | 115.507 | 0.966 | 0.983 | 10.800 | 1 |
| 481 | 37.049 | 6.739 | 6.393 | 18.930 | 1 |
| 490 | 112.794 | 1.825 | 5.072 | 7.809 | 1 |
| 561 | 109.704 | 1.109 | 2.627 | 5.063 | 1 |
| 632 | 112.414 | 2.426 | 3.535 | 6.977 | 1 |
| 703 | 111.265 | 1.582 | 2.511 | 4.611 | 1 |
| 774 | 99.344 | 2.302 | 11.432 | 5.852 | 1 |
| 845 | 96.624 | 1.705 | 13.970 | 23.279 | 2 |
| 1128 | 110.556 | 1.347 | 3.963 | 10.752 | 2 |
| 1200 | 111.624 | 1.448 | 7.559 | 3.628 | 1 |
| 1413 | 105.760 | 1.221 | 9.224 | 6.939 | 1 |

All fifteen IDs reached paint. Ten were painted in the recurring band. A second paint followed ID 419
within 0.983 ms. ID 481 took 6.739 ms to reach paint. The gap
around ID 845 was 23.279 ms. The successors to IDs 845 and 1128
each reported two accumulated updates. Physical scanout remains
unproven.

## Active versus idle

The active benchmark uses a visible dock, scripted lens motion and
Island transitions. The active profile disables idle reduction because
the scripted lens does not produce physical input. The separate idle
test leaves that policy on. No synthetic
frames are counted and the 12.5 ms threshold is unchanged.

## First build private desktop checks

A test-only selector substitutes the fixture HWND for the foreground
handle on a non-input desktop. The Windows visibility checks, client
coordinates, monitor bounds and RustBar windows are real. Lock, unlock
and tray messages target the test window only. No user lock occurs.
The wake test forces the idle flag then calls the dock input handler.
Times end at render entry, excluding physical input and scanout.

| Wake | Milliseconds |
| --- | ---: |
| 1 | 10.333 |
| 2 | 9.905 |
| 3 | 7.512 |
| 4 | 8.134 |
| 5 | 8.016 |
| 6 | 8.551 |
| 7 | 8.988 |
| 8 | 0.056 |

Median 8.342 ms.

- dock handled simulated lock and unlock
- dock passed partial coverage
- dock passed primary coverage
- dock tray callback opened and dismissed the dashboard
- dock passed secondary coverage
- dock passed span coverage
- taskbar handled simulated lock and unlock
- taskbar passed partial coverage
- taskbar passed primary coverage
- taskbar tray callback opened and dismissed the dashboard
- taskbar passed secondary coverage
- taskbar passed span coverage

## Follow-up wake checks

The shared artwork build passed the same coverage, tray and simulated lock checks.
Wake to render entry in microseconds was 1345, 911, 4536, 11972, 13374, 13643, 463, 481.
Median 2.941 ms.

## First build private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 1 | 25.787 | 16.748 |
| queue | 719 | 0 | 22.185 | 16.859 |
| event | 719 | 0 | 21.967 | 16.825 |

## 4K 120 Hz comparison

The first build ran three modes. The second pair used adaptive delivery
after sharing Island artwork and skipping unchanged task strip redraws.
The third pair compared two worker profiles with identical UI code.
Each mode ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.40 first control | 2872 | 9 | 8 | 22.593 | 10 | 1 |
| 0.3.41 first adaptive | 2877 | 18 | 16 | 19.315 | 14 | 1 |
| 0.3.41 first queue | 2875 | 24 | 22 | 20.323 | 11 | 1 |
| 0.3.41 first event | 2874 | 19 | 19 | 18.960 | 14 | 0 |
| 0.3.40 paired control | 2875 | 15 | 15 | 17.665 | 10 | 1 |
| 0.3.41 shared artwork | 2874 | 22 | 22 | 18.445 | 7 | 0 |
| 0.3.41 shared artwork repeat | 2878 | 8 | 8 | 19.270 | 10 | 1 |
| 0.3.41 Games worker | 2875 | 14 | 14 | 16.797 | 10 | 1 |

## Shared artwork callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 12 | 16.285 | 109.804 | 16.213 | 16.225 |
| 1 | 225 | 13.136 | 107.139 | 12.957 | 12.966 |
| 1 | 296 | 18.445 | 110.350 | 12.656 | 12.664 |
| 1 | 438 | 15.870 | 111.974 | 12.335 | 12.341 |
| 1 | 651 | 14.733 | 112.971 | 12.400 | 12.405 |
| 1 | 793 | 14.219 | 108.384 | 14.136 | 14.154 |
| 1 | 865 | 14.453 | 118.523 | 7.588 | 7.597 |
| 1 | 935 | 13.629 | 112.006 | 8.185 | 8.190 |
| 1 | 1006 | 14.392 | 110.776 | 12.657 | 12.665 |
| 1 | 1076 | 13.434 | 107.755 | 13.309 | 13.338 |
| 1 | 1147 | 13.677 | 105.923 | 13.609 | 13.620 |
| 1 | 1219 | 13.442 | 111.842 | 13.396 | 13.404 |
| 1 | 1432 | 13.497 | 105.743 | 11.489 | 11.503 |
| 2 | 180 | 14.860 | 106.829 | 13.195 | 13.204 |
| 2 | 465 | 13.641 | 105.669 | 13.042 | 13.055 |
| 2 | 537 | 16.007 | 114.359 | 14.135 | 14.145 |
| 2 | 750 | 15.309 | 107.671 | 13.514 | 13.525 |
| 2 | 893 | 13.193 | 109.532 | 13.141 | 13.153 |
| 2 | 964 | 13.800 | 108.103 | 13.756 | 13.765 |
| 2 | 1107 | 16.643 | 115.122 | 15.008 | 15.021 |
| 2 | 1249 | 16.295 | 110.654 | 16.207 | 16.214 |
| 2 | 1320 | 15.179 | 107.520 | 13.398 | 13.405 |

## Shared artwork missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 739 | 9.436 | 2.442 | 3.487 | 1 |
| 810 | 0.931 | 10.930 | 7.037 | 1 |
| 881 | 6.609 | 2.618 | 3.392 | 1 |
| 1024 | 1.980 | 6.352 | 5.589 | 1 |
| 1095 | 1.385 | 8.555 | 2.363 | 1 |
| 1237 | 1.447 | 8.111 | 4.056 | 1 |
| 1380 | 3.730 | 7.216 | 15.864 | 1 |

## Games worker callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 224 | 15.811 | 109.331 | 13.933 | 13.945 |
| 1 | 366 | 12.509 | 110.218 | 12.431 | 12.439 |
| 1 | 580 | 13.585 | 113.559 | 9.843 | 9.849 |
| 1 | 722 | 12.797 | 116.850 | 10.570 | 10.577 |
| 2 | 114 | 16.507 | 112.204 | 16.428 | 16.441 |
| 2 | 255 | 16.797 | 108.464 | 9.659 | 9.668 |
| 2 | 468 | 14.399 | 108.059 | 10.231 | 10.238 |
| 2 | 539 | 15.006 | 106.603 | 14.479 | 14.488 |
| 2 | 611 | 15.007 | 112.864 | 10.378 | 10.392 |
| 2 | 682 | 13.759 | 109.600 | 9.603 | 9.609 |
| 2 | 1038 | 13.087 | 106.964 | 11.046 | 11.050 |
| 2 | 1109 | 13.325 | 105.160 | 11.134 | 11.139 |
| 2 | 1252 | 13.068 | 109.133 | 11.020 | 11.028 |
| 2 | 1394 | 15.742 | 107.723 | 15.678 | 15.691 |

## Games worker missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |
| 30 | 16.290 | 1.144 | 15.718 | 1 |
| 171 | 0.811 | 9.028 | 8.814 | 1 |
| 457 | 3.207 | 0.988 | 4.703 | 1 |
| 480 | 6.202 | 5.266 | 18.432 | 1 |
| 669 | 0.807 | 10.713 | 13.791 | 1 |
| 741 | 1.855 | 4.048 | 5.530 | 1 |
| 1024 | 1.176 | 9.499 | 4.153 | 1 |
| 1238 | 9.528 | 1.615 | 3.918 | 1 |
| 1381 | 1.039 | 8.589 | 4.850 | 1 |
| 1389 | 0.905 | 8.391 | 17.104 | 2 |

## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |
| clock341-new1.marked | 40 / 38 | 8.332 | 8.793 |
| clock341-new1.native | 71 / 33 | 8.333 | 8.373 |
| clock341-new2.native | 47 / 30 | 8.330 | 8.539 |
| clock341-old1.marked | 37 / 77 | 8.333 | 16.097 |
| clock341-old1.native | 20 / 58 | 8.333 | 8.356 |
| clock341-old2.native | 39 / 34 | 8.332 | 8.376 |
| final341-new1.marked | 57 / 32 | 8.333 | 8.484 |
| final341-new1.native | 70 / 63 | 8.327 | 8.724 |
| final341-new2.native | 59 / 59 | 8.334 | 8.646 |
| final341-old1.marked | 29 / 59 | 8.332 | 8.736 |
| final341-old1.native | 54 / 50 | 8.329 | 8.605 |
| final341-old2.native | 51 / 73 | 8.331 | 13.956 |
| ship341-event1.marked | 76 / 71 | 8.328 | 8.414 |
| ship341-event1.native | 77 / 57 | 8.320 | 11.306 |
| ship341-event2.native | 22 / 30 | 8.334 | 8.549 |
| ship341-new1.marked | 77 / 65 | 8.324 | 10.431 |
| ship341-new1.native | 63 / 76 | 8.303 | 8.785 |
| ship341-new2.native | 42 / 60 | 8.330 | 8.820 |
| ship341-old1.marked | 33 / 93 | 8.341 | 8.488 |
| ship341-old1.native | 73 / 65 | 8.331 | 9.208 |
| ship341-old2.native | 49 / 21 | 8.319 | 8.821 |
| ship341-queue1.marked | 73 / 63 | 8.336 | 8.537 |
| ship341-queue1.native | 60 / 94 | 8.328 | 12.848 |
| ship341-queue2.native | 96 / 55 | 8.335 | 8.392 |

## Event delivery

| Pass | Draw offers | Merged | Fallback |
| --- | ---: | ---: | ---: |
| clock341-new1.marked | 5 | 4 | 1 |
| clock341-new1.native | 3 | 2 | 0 |
| clock341-new2.native | 4 | 2 | 0 |
| clock341-old1.marked | 6 | 1 | 0 |
| clock341-old1.native | 4 | 1 | 0 |
| clock341-old2.native | 4 | 2 | 0 |
| final341-new1.marked | 5 | 1 | 0 |
| final341-new1.native | 4 | 4 | 1 |
| final341-new2.native | 8 | 7 | 0 |
| final341-old1.marked | 4 | 3 | 0 |
| final341-old1.native | 3 | 3 | 0 |
| final341-old2.native | 5 | 2 | 0 |
| ship341-event1.marked | 5 | 1 | 1 |
| ship341-event1.native | 6 | 3 | 1 |
| ship341-event2.native | 2 | 1 | 1 |
| ship341-new1.marked | 6 | 3 | 0 |
| ship341-new1.native | 14 | 2 | 0 |
| ship341-new2.native | 5 | 2 | 0 |
| ship341-old1.marked | 5 | 2 | 0 |
| ship341-old1.native | 2 | 4 | 0 |
| ship341-old2.native | 3 | 1 | 0 |
| ship341-queue1.marked | 0 | 2 | 0 |
| ship341-queue1.native | 0 | 1 | 0 |
| ship341-queue2.native | 0 | 3 | 0 |

## Interpretation

The first launch did not meet the placement check and was excluded
before acquisition. The placement wait now allows six seconds. The
measurement interval and monitor checks are unchanged.

The shipping build shares four scene textures across tiles and full
pages. The first prototype held eight. Unchanged secondary strips skip
redraw requests. The shipped code also avoids requesting a second routine
redraw while a motion frame is pending.

The shipping binary recorded 22 delays over 2,874 callbacks in one
series and eight over 2,878 in the repeat. The marked passes missed
7 of 1,440 IDs and 10 of 1,438 respectively. All 30 delays ended in
the recurring band. At ID 296 in the first series the worker woke at
12.656 ms and the UI received the signal at 18.402 ms after another
wake. IDs 865 and 935 had draw returns above 13 ms. On the first
marked pass ID 739 took 9.436 ms to reach paint. The next paint
followed 2.442 ms later.

The Games scheduling experiment reduced the peak to 16.797 ms but had
14 late intervals versus eight on the same UI with Playback. Both
marked passes missed ten IDs. The Games change was removed. The release
retains Playback. Load varied and neither comparison establishes a
repeatable overall improvement or proves physical display of every frame.

Both displays were verified at 3840 × 2160 and 60 Hz after testing.
Replay with `python -X utf8 scripts/smart-timing.py`.
