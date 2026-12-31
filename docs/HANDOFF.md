# 4K callback handoff and output markers

The same 3840 × 2160 secondary ran at 120 Hz for each capture. The primary stayed at 60 Hz. Both screens were restored to 60 Hz. Each pass covers 12 seconds. The late threshold is strictly above 12.5 ms. Band counts use the [previously identified](SCHEDULER.md) 100–120 ms range within the 593.75 ms period on this boot. The counter runs at 10 MHz. CPU readings bracket each pass. They do not control competing workloads.

## Native callbacks and independent marked passes

Archive refers to the previous release. Placement used only the old executable. Default and limited compare normal scheduling against a temporary restriction of the entire disposable test process to logical processors 21, 30 and 31. First compares normal scheduling on both versions. Final repeats the comparison with the notification history fix included in 0.3.20. Repeat reverses the order on the exact same final binaries after the 292.99 ms stall. The first four passes in each comparison reverse the order. The two marked passes use Desktop Duplication.

| Series | Version | Mode | CPU % | Calls | p95 ms | Peak ms | Late | In band | Unseen |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Archive | 0.3.19 | native | 49/25 | 1439 | 8.71 | 17.96 | 5 | 5 | — |
| Archive | 0.3.19 | native | 17/31 | 1440 | 8.62 | 15.56 | 4 | 4 | — |
| Archive | 0.3.19 | marked | 30/28 | 1436 | 8.85 | 20.25 | 9 | 8 | 3 |
| Default | 0.3.19 | native | 87/82 | 1435 | 8.93 | 21.65 | 8 | 8 | — |
| Limited | 0.3.19 | native | 79/88 | 1433 | 8.99 | 21.20 | 13 | 11 | — |
| Limited | 0.3.19 | native | 84/73 | 1437 | 9.22 | 18.31 | 16 | 13 | — |
| Default | 0.3.19 | native | 74/91 | 1433 | 9.13 | 21.22 | 14 | 13 | — |
| Limited | 0.3.19 | marked | 82/100 | 1429 | 9.18 | 19.51 | 17 | 10 | 99 |
| Default | 0.3.19 | marked | 100/66 | 1438 | 9.16 | 17.08 | 17 | 12 | 78 |
| First | 0.3.19 | native | 76/67 | 1437 | 8.77 | 19.40 | 8 | 8 | — |
| First | 0.3.20 | native | 54/91 | 1439 | 8.86 | 17.41 | 6 | 5 | — |
| First | 0.3.20 | native | 88/46 | 1440 | 8.84 | 16.52 | 6 | 6 | — |
| First | 0.3.19 | native | 57/40 | 1436 | 9.25 | 23.46 | 11 | 11 | — |
| First | 0.3.20 | marked | 43/93 | 1436 | 9.03 | 17.00 | 7 | 6 | 11 |
| First | 0.3.19 | marked | 99/63 | 1439 | 8.81 | 18.75 | 4 | 4 | 4 |
| Final | 0.3.19 | native | 68/97 | 1440 | 9.00 | 16.08 | 7 | 7 | — |
| Final | 0.3.20 | native | 97/99 | 1435 | 9.07 | 23.28 | 12 | 11 | — |
| Final | 0.3.20 | native | 100/74 | 1397 | 9.06 | 292.99 | 17 | 11 | — |
| Final | 0.3.19 | native | 83/84 | 1436 | 8.94 | 18.77 | 10 | 9 | — |
| Final | 0.3.20 | marked | 70/57 | 1435 | 9.18 | 24.84 | 11 | 9 | 25 |
| Final | 0.3.19 | marked | 74/62 | 1437 | 8.80 | 21.49 | 6 | 6 | 8 |
| Repeat | 0.3.20 | native | 93/99 | 1438 | 9.35 | 20.49 | 15 | 11 | — |
| Repeat | 0.3.19 | native | 100/73 | 1437 | 8.87 | 23.00 | 7 | 6 | — |
| Repeat | 0.3.19 | native | 76/55 | 1440 | 9.01 | 16.45 | 7 | 7 | — |
| Repeat | 0.3.20 | native | 60/65 | 1436 | 8.82 | 21.83 | 10 | 9 | — |
| Repeat | 0.3.19 | marked | 65/93 | 1436 | 9.14 | 17.99 | 11 | 10 | 9 |
| Repeat | 0.3.20 | marked | 99/88 | 1439 | 9.13 | 19.62 | 11 | 11 | 15 |

## Late intervals in the original and final builds

All columns after ID are milliseconds. Prior return and wake are both relative to the preceding callback and overlap. Retrieval includes promoted clock messages. Wake measures time since the previous callback, including the normal wait for the next tick. The post timestamp precedes PostMessageW. The queue interval includes posting and the time until message retrieval. It cannot distinguish an unavailable UI thread from time spent in the OS. A dash means no ordered pair was available within this interval.

| Version | Pass | ID | Interval | Prior draw returned | To wake | Wake to post | Post attempt to dequeue | Dequeue to callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.19 | 1 | 90 | 12.5005 | 0.715 | 8.293 | 0.007 | 4.155 | 0.045 |
| 0.3.19 | 1 | 446 | 17.9592 | 0.934 | 13.235 | 0.009 | 4.642 | 0.074 |
| 0.3.19 | 1 | 944 | 13.1776 | 1.432 | 12.253 | 0.019 | 0.575 | 0.331 |
| 0.3.19 | 1 | 1229 | 16.3917 | 1.242 | 11.025 | 0.006 | 5.217 | 0.143 |
| 0.3.19 | 1 | 1300 | 14.6582 | 1.347 | 8.286 | 0.006 | 6.017 | 0.349 |
| 0.3.19 | 2 | 522 | 12.6594 | 1.358 | 12.561 | 0.009 | 0.050 | 0.040 |
| 0.3.19 | 2 | 736 | 15.5556 | 2.095 | 13.427 | 0.010 | 2.093 | 0.026 |
| 0.3.19 | 2 | 807 | 13.3213 | 1.338 | 8.217 | 0.005 | 5.028 | 0.070 |
| 0.3.19 | 2 | 950 | 13.1525 | 1.379 | 10.685 | 0.009 | 2.426 | 0.032 |
| 0.3.20 | 1 | 33 | 17.1886 | 0.865 | 12.812 | 0.018 | 2.048 | 2.310 |
| 0.3.20 | 1 | 176 | 14.6863 | 6.371 | 10.339 | 0.009 | 3.517 | 0.822 |
| 0.3.20 | 1 | 318 | 12.9051 | 0.835 | 9.133 | 0.016 | 3.654 | 0.103 |
| 0.3.20 | 1 | 389 | 16.6617 | 1.194 | 13.041 | 0.016 | 3.436 | 0.169 |
| 0.3.20 | 1 | 460 | 18.0346 | 0.936 | 8.226 | 0.013 | 9.583 | 0.213 |
| 0.3.20 | 1 | 481 | 13.6063 | 11.233 | 7.914 | 0.009 | 5.666 | 0.018 |
| 0.3.20 | 1 | 602 | 13.3487 | 1.973 | 10.428 | 0.014 | 2.801 | 0.106 |
| 0.3.20 | 1 | 887 | 21.9015 | 2.117 | 10.999 | 0.006 | 9.645 | 1.251 |
| 0.3.20 | 1 | 957 | 21.1093 | 1.884 | 11.351 | 0.006 | 9.587 | 0.166 |
| 0.3.20 | 1 | 1170 | 13.7432 | 1.157 | 11.389 | 0.012 | 2.147 | 0.196 |
| 0.3.20 | 1 | 1241 | 23.2841 | 1.768 | 12.043 | 0.013 | 10.818 | 0.409 |
| 0.3.20 | 1 | 1311 | 17.3896 | 1.996 | 8.264 | 0.008 | 8.902 | 0.215 |
| 0.3.20 | 2 | 33 | 15.1203 | 1.213 | 9.202 | 0.008 | 5.824 | 0.086 |
| 0.3.20 | 2 | 104 | 19.5898 | 0.938 | 15.539 | 0.017 | 3.922 | 0.112 |
| 0.3.20 | 2 | 317 | 14.5478 | 1.128 | 14.388 | 0.019 | 0.095 | 0.046 |
| 0.3.20 | 2 | 388 | 13.7503 | 1.125 | 13.074 | 0.014 | 0.630 | 0.033 |
| 0.3.20 | 2 | 460 | 15.7748 | 15.578 | 8.613 | 0.020 | 7.125 | 0.017 |
| 0.3.20 | 2 | 466 | 16.7476 | 16.104 | 7.894 | 0.019 | 8.770 | 0.064 |
| 0.3.20 | 2 | 546 | 292.9879 | 1.202 | 7.882 | 0.008 | 284.953 | 0.145 |
| 0.3.20 | 2 | 614 | 28.3877 | 28.276 | 8.194 | 0.041 | 20.141 | 0.011 |
| 0.3.20 | 2 | 636 | 15.2454 | 0.978 | 7.400 | 0.009 | 6.959 | 0.878 |
| 0.3.20 | 2 | 668 | 13.6467 | 3.274 | 13.055 | 0.016 | 0.452 | 0.124 |
| 0.3.20 | 2 | 798 | 13.0012 | 1.534 | 8.621 | 0.026 | 4.204 | 0.152 |
| 0.3.20 | 2 | 803 | 36.7490 | 35.072 | 7.771 | 0.017 | 28.638 | 0.324 |
| 0.3.20 | 2 | 847 | 15.6812 | 1.313 | 12.679 | 0.016 | 2.902 | 0.083 |
| 0.3.20 | 2 | 918 | 18.6743 | 1.363 | 13.242 | 0.025 | 5.277 | 0.130 |
| 0.3.20 | 2 | 1060 | 13.6341 | 1.854 | 10.208 | 0.012 | 3.380 | 0.034 |
| 0.3.20 | 2 | 1203 | 15.2441 | 4.293 | 8.202 | 0.007 | 4.269 | 2.766 |
| 0.3.20 | 2 | 1345 | 18.0685 | 1.286 | 14.060 | 0.025 | 3.690 | 0.294 |

All nine preceding draw requests returned within 2.10 ms, before the next post. Three of the original nine intervals woke at approximately 8.3 ms but took another 4–6 ms to dequeue. In the other six the wait to wake exceeded 10 ms. In all nine the signal was posted within 0.03 ms of wake. The common phase matches a scheduler transition measured separately. No trace here identifies an exclusive upstream trigger.

The second final 0.3.20 pass started at 100% CPU load. Its largest interval was 292.99 ms. The previous request returned after 1.202 ms, wake occurred after 7.882 ms and the post attempt after 7.891 ms. The UI retrieved the message at 292.843 ms. There was no second wake in the interval. This isolates a 284.953 ms gap but cannot distinguish a blocking post, a long system stall and descheduling without a concurrent OS trace. The other interval above 30 ms lasted 36.75 ms and had three merged ticks before retrieval.

## Missing output markers

Times are in milliseconds. Previous output offset is the timestamp of the last output sample with an earlier ID minus the missing ID's paint time. A positive offset means the earlier ID was still sampled after the paint. Accumulated is the desktop update count for the first observed successor.

| Version | ID | Callback to paint | Next paint | Previous output offset | Output gap | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.3.19 | 443 | 0.645 | 2.200 | 6.066 | 2.840 | 1 |
| 0.3.19 | 481 | 7.718 | 4.657 | 3.197 | 10.631 | 1 |
| 0.3.19 | 723 | 1.984 | 3.807 | 7.018 | 7.064 | 1 |
| 0.3.20 | 101 | 0.722 | 4.612 | 2.155 | 11.997 | 1 |
| 0.3.20 | 315 | 0.792 | 8.522 | 8.817 | 6.546 | 1 |
| 0.3.20 | 317 | 0.654 | 8.762 | 1.197 | 26.651 | 3 |
| 0.3.20 | 318 | 0.793 | 8.113 | -7.565 | 26.651 | 3 |
| 0.3.20 | 340 | 0.723 | 8.201 | 8.724 | 7.310 | 1 |
| 0.3.20 | 386 | 1.855 | 1.320 | -3.027 | 15.034 | 1 |
| 0.3.20 | 456 | 0.896 | 10.181 | 11.110 | 4.570 | 1 |
| 0.3.20 | 473 | 0.895 | 7.922 | 8.411 | 8.445 | 1 |
| 0.3.20 | 527 | 2.931 | 3.126 | -3.202 | 17.939 | 1 |
| 0.3.20 | 599 | 2.643 | 3.179 | 14.478 | 8.760 | 1 |
| 0.3.20 | 601 | 1.924 | 8.253 | 14.341 | 6.498 | 1 |
| 0.3.20 | 606 | 2.573 | 8.160 | 9.238 | 9.812 | 1 |
| 0.3.20 | 610 | 4.160 | 7.250 | 10.578 | 7.966 | 1 |
| 0.3.20 | 614 | 3.997 | 7.183 | 8.021 | 8.818 | 1 |
| 0.3.20 | 669 | 1.086 | 12.142 | 12.604 | 5.754 | 1 |
| 0.3.20 | 698 | 1.435 | 6.805 | 8.929 | 12.198 | 1 |
| 0.3.20 | 701 | 1.843 | 8.884 | 13.766 | 6.277 | 1 |
| 0.3.20 | 740 | 6.725 | 5.427 | 6.488 | 4.712 | 1 |
| 0.3.20 | 812 | 2.745 | 2.988 | 0.457 | 18.512 | 1 |
| 0.3.20 | 883 | 5.963 | 2.959 | -1.456 | 11.255 | 1 |
| 0.3.20 | 954 | 2.045 | 2.703 | 3.474 | 7.052 | 1 |
| 0.3.20 | 1059 | 1.281 | 8.858 | 13.420 | 12.680 | 1 |
| 0.3.20 | 1061 | 1.158 | 8.333 | 9.708 | 5.971 | 1 |
| 0.3.20 | 1095 | 0.859 | 9.351 | 2.825 | 17.467 | 1 |
| 0.3.20 | 1380 | 3.089 | 1.840 | -1.257 | 10.418 | 1 |

All three original IDs reached paint. The next paints followed after 2.20, 4.66 and 3.81 ms. ID 480 appeared twice before 482. The missing ID 481 was the first Live Island expansion in the original run. In the first 0.3.20 comparison the expansion occurred at ID 480, which was observed. The next ID 481 was still absent. IDs 166, 174 and 307 in that run were followed by samples with two accumulated updates. Each observed successor reports one update. No measurement here establishes whether the missing images reached physical scanout.

## Independent processor comparison

The [counter probe](../scripts/clock-control.cpp) ran on alternating sets of logical processors in even, odd, odd, even order. The odd probe changed only the starting index. Each row summarizes 32 predicted windows. Gaps include interrupts and preemption. Empty windows are counted separately.

| Logical processor | Median maximum gap ms | p90 maximum gap ms | Missed windows |
| ---: | ---: | ---: | ---: |
| 0 | 9.394 | 14.318 | 0 |
| 1 | 9.736 | 13.438 | 0 |
| 2 | 8.372 | 18.806 | 0 |
| 3 | 6.513 | 11.695 | 0 |
| 4 | 4.060 | 9.104 | 0 |
| 5 | 4.612 | 9.234 | 0 |
| 6 | 3.851 | 15.266 | 0 |
| 7 | 3.933 | 9.134 | 0 |
| 8 | 4.529 | 10.684 | 0 |
| 9 | 3.670 | 8.396 | 0 |
| 10 | 3.500 | 10.529 | 0 |
| 11 | 3.699 | 7.664 | 0 |
| 12 | 4.538 | 24.094 | 0 |
| 13 | 3.670 | 23.165 | 1 |
| 14 | 3.884 | 6.280 | 0 |
| 15 | 3.930 | 7.060 | 0 |
| 16 | 7.459 | 17.486 | 0 |
| 17 | 7.834 | 13.333 | 0 |
| 18 | 8.420 | 20.569 | 0 |
| 19 | 7.294 | 16.214 | 0 |
| 20 | 4.129 | 8.255 | 0 |
| 21 | 2.856 | 4.638 | 0 |
| 22 | 3.743 | 8.572 | 0 |
| 23 | 3.528 | 11.637 | 0 |
| 24 | 3.873 | 6.933 | 0 |
| 25 | 4.030 | 6.433 | 0 |
| 26 | 3.442 | 7.452 | 0 |
| 27 | 3.467 | 8.952 | 0 |
| 28 | 3.946 | 10.772 | 0 |
| 29 | 3.710 | 10.789 | 2 |
| 30 | 2.475 | 4.070 | 0 |
| 31 | 2.331 | 4.557 | 0 |

Limiting placement to three processors with low observed gaps increased late intervals from 22 to 29 across the two native passes. The shipping build preserves Windows placement. In the first comparison, 0.3.19 had 19 late callbacks and 0.3.20 had 12. The first marked comparison had 4 unobserved IDs on 0.3.19 and 11 on 0.3.20. In the final and repeat native passes together, 0.3.20 logged 54 late intervals in 5,706 callbacks versus 31 in 5,753 for 0.3.19. The 292.99 ms stall did not recur in the repeat, which peaked at 21.83 ms on 0.3.20. Host load varied. The final comparison indicates a regression risk and the cause remains open. Replay with `python -X utf8 scripts/handoff-report.py` from the repository root.
