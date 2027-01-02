# Glass optics timing

The native callback limit is strictly above 12.5 ms. Stage times are relative
to the previous callback. A dash means no matching event before that callback
interval ended. Signaling can return after the UI has already consumed a tick.
Marked output is sampled in a separate run. Phase is measured modulo 593.75 ms.

## 0.3.43 release control

| Pass | ID | Interval ms | Phase ms | Prior draw return | First wake | Signal complete | UI receipt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 276 | 12.949 | 103.510 | 1.009 | 8.316 | — | 12.922 |
| 1 | 277 | 12.661 | 116.171 | 0.937 | 12.009 | 12.024 | 12.629 |
| 1 | 489 | 18.120 | 110.889 | 2.307 | 18.026 | 18.053 | 18.085 |
| 1 | 916 | 13.832 | 110.893 | 1.872 | 13.218 | 13.232 | 13.809 |
| 1 | 1058 | 14.650 | 107.588 | 1.222 | 12.973 | 14.593 | 14.613 |
| 1 | 1129 | 16.856 | 107.756 | 1.607 | 8.255 | 8.265 | 16.826 |
| 1 | 1271 | 13.499 | 108.641 | 1.892 | 11.073 | 13.451 | 13.467 |
| 1 | 1413 | 17.658 | 108.583 | 0.728 | 10.127 | 10.135 | 17.642 |
| 2 | 889 | 12.615 | 118.029 | 12.526 | 11.833 | 11.840 | 12.608 |

| Unseen ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 35 | 102.073 | 2.441 | 6.495 | 2.643 | 1 |
| 107 | 106.856 | 0.810 | 9.669 | 9.171 | 1 |
| 320 | 103.774 | 2.845 | 6.448 | 8.748 | 1 |
| 393 | 118.163 | 0.569 | 5.239 | 2.670 | 1 |
| 748 | 115.054 | 4.946 | 1.577 | 8.498 | 1 |
| 890 | 103.069 | 3.131 | 10.503 | 18.543 | 2 |
| 961 | 101.277 | 3.373 | 6.984 | 11.218 | 1 |
| 1033 | 113.125 | 5.133 | 1.080 | 10.135 | 1 |
| 1104 | 111.365 | 5.344 | 3.853 | 7.220 | 1 |

Three first wakes exceeded the limit. The UI received IDs 1129 and 1413
after another worker wake. ID 889 was still finishing the previous draw
at 12.526 ms. All nine late callbacks and all nine unseen paint timestamps
landed in the 100–120 ms phase band. Timing alone cannot identify the cause.

Every unseen ID reached paint. IDs 748 and 1033 had another paint within
two milliseconds. ID 890 had an 18.543 ms output gap and the only successor
with multiple accumulated updates. These samples cannot prove physical scanout.

## 0.3.44

The foreground pump checks for a ready event between runnables. It leaves
delivery to the existing pump and reuses a single queue receiver per batch.
No replacement timestamps or synthetic ticks are inserted. This targets
contention after wake and cannot repair a late compositor wake itself.

Replay with `python -X utf8 scripts/glass-timing.py`.

## Isolated 60 Hz Island meter

Each mode used a disposable desktop profile. All meters stopped sampling
at completion. These runs do not establish 120 Hz behavior.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |
| adaptive | 719 | 2 | 28.612 | 16.892 |
| queue | 719 | 3 | 28.819 | 17.011 |
| event | 719 | 2 | 25.477 | 16.843 |

## Paired 4K 120 Hz comparison

Windows detected both monitors. Only DISPLAY1 changed to 120 Hz. Both
returned to 3840 × 2160 at 60 Hz. Native runs used ABBA order starting
with 0.3.44. The two marked passes ran separately. The tests used the
default dock and Island and did not measure the cost of glass rendering.

| Version | Late / intervals | Peak ms | In band | Unseen / painted | CPU before / after by pass |
| --- | ---: | ---: | ---: | ---: | --- |
| 0.3.43 | 25 / 2863 | 52.696 | 24 | 10 / 1437 | 71 / 97, 96 / 94 |
| 0.3.44 | 27 / 2867 | 49.774 | 25 | 19 / 1438 | 86 / 65, 93 / 74 |

The new build had more late callbacks and unseen IDs. At ID 436 the
worker woke at 8.248 ms, completed the post at 13.225 ms and merged
four more ticks before the UI dequeued the message at 49.753 ms. The
older build showed a similar sequence at ID 52. Neither trace identifies
what blocked the UI. No batch-yield events were recorded. This run does
not demonstrate a benefit from the pump change. VIS-13 remains open.

### 0.3.44 callback and marker details

| Pass | ID | Interval ms | Phase ms | Prior draw return | First wake | Signal complete | UI receipt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 19 | 20.679 | 113.634 | 0.920 | 20.611 | 20.627 | 20.645 |
| 1 | 90 | 13.422 | 112.641 | 0.527 | 13.356 | 13.370 | 13.410 |
| 1 | 232 | 15.036 | 110.146 | 0.592 | 14.594 | 14.617 | 14.991 |
| 1 | 303 | 15.632 | 108.746 | 1.131 | 10.679 | 15.550 | 15.567 |
| 1 | 436 | 49.774 | 63.733 | 1.070 | 8.248 | 13.225 | 49.753 |
| 1 | 442 | 13.239 | 110.503 | 0.884 | 11.029 | 13.179 | 13.215 |
| 1 | 584 | 13.978 | 107.114 | 1.759 | 13.698 | 13.715 | 13.931 |
| 1 | 655 | 13.579 | 104.678 | 2.784 | 10.158 | — | 13.551 |
| 1 | 797 | 15.397 | 110.766 | 1.732 | 15.093 | 15.120 | 15.352 |
| 1 | 869 | 13.447 | 114.967 | 8.299 | 13.334 | 13.347 | 13.413 |
| 1 | 939 | 15.326 | 106.491 | 1.069 | 11.271 | — | 15.297 |
| 1 | 1011 | 13.277 | 110.723 | 1.193 | 13.206 | 13.223 | 13.239 |
| 1 | 1153 | 17.959 | 111.253 | 1.044 | 17.898 | 17.911 | 17.929 |
| 1 | 1295 | 13.150 | 110.683 | 11.567 | 13.082 | 13.094 | 13.118 |
| 1 | 1366 | 15.435 | 110.894 | 1.375 | 15.319 | 15.348 | 15.369 |
| 2 | 71 | 18.039 | 515.487 | 1.674 | 8.251 | 8.274 | 17.996 |
| 2 | 93 | 17.297 | 112.593 | 0.849 | 12.645 | 16.080 | 17.253 |
| 2 | 163 | 16.084 | 109.341 | 1.481 | 14.109 | 14.123 | 16.040 |
| 2 | 234 | 19.044 | 110.208 | 1.258 | 8.293 | 8.304 | 19.006 |
| 2 | 305 | 14.522 | 112.190 | 8.468 | 13.940 | 13.968 | 14.491 |
| 2 | 376 | 18.943 | 114.450 | 1.165 | 10.511 | 10.622 | 18.922 |
| 2 | 660 | 12.930 | 108.368 | 0.936 | 10.539 | 12.517 | 12.915 |
| 2 | 802 | 14.700 | 106.026 | 1.345 | 14.429 | 14.630 | 14.654 |
| 2 | 874 | 15.334 | 112.947 | 3.514 | 9.960 | 10.698 | 15.303 |
| 2 | 945 | 14.731 | 110.329 | 2.095 | 11.051 | 11.065 | 14.703 |
| 2 | 1087 | 15.995 | 107.570 | 1.577 | 9.992 | 14.784 | 15.962 |
| 2 | 1230 | 16.593 | 112.231 | 1.150 | 8.806 | 14.233 | 16.563 |

| Unseen ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 416.016 | 1.181 | 7.916 | 10.257 | 1 |
| 96 | 12.080 | 1.332 | 8.550 | 7.848 | 1 |
| 107 | 106.913 | 1.182 | 7.467 | 7.569 | 1 |
| 178 | 106.654 | 0.976 | 2.607 | 4.341 | 1 |
| 250 | 114.666 | 1.246 | 3.516 | 6.041 | 1 |
| 276 | 324.435 | 1.105 | 8.338 | 6.701 | 1 |
| 321 | 112.564 | 0.961 | 0.813 | 4.253 | 1 |
| 331 | 188.746 | 0.910 | 8.506 | 8.132 | 1 |
| 392 | 110.008 | 0.974 | 3.231 | 3.930 | 1 |
| 463 | 100.720 | 0.426 | 8.604 | 14.412 | 1 |
| 480 | 248.452 | 6.491 | 5.020 | 20.701 | 1 |
| 486 | 295.231 | 3.202 | 6.317 | 5.868 | 1 |
| 889 | 97.584 | 1.306 | 9.584 | 16.419 | 2 |
| 960 | 95.647 | 1.396 | 12.971 | 6.847 | 1 |
| 962 | 112.477 | 1.645 | 8.046 | 3.322 | 1 |
| 1103 | 104.494 | 6.048 | 5.730 | 12.156 | 1 |
| 1175 | 105.837 | 1.035 | 8.681 | 6.022 | 1 |
| 1246 | 107.999 | 1.018 | 4.021 | 5.339 | 1 |
| 1317 | 107.618 | 1.256 | 1.990 | 4.646 | 1 |
