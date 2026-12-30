# Windows frame delivery · 0.3.12

The two paired passes used the same 0.3.11 executable and a 3840 × 2160 secondary
display at 120 Hz. Each run covered four seconds each of dock magnification,
Island expansion and page changes after warm-up. CPU readings bracket each
run and do not measure average load. Run order reversed in pass two.

Pass one tests a single pending message per visible window. Pass two also
limits foreground task batches to 2 ms and requests multimedia scheduling
during animation. Pass three uses the final build without diagnostic writes during painting.
Pass four uses the same binary as pass three, reverses run order and
changes only the marked reader to a nonblocking 32-slot queue with
above-normal priority. Both are separate checks. Load was not controlled.
The native runs have no output reader. The marked runs use Desktop Duplication.

| Pass | Version | Mode | CPU % | Calls/s | p95 ms | Max ms | Over 12.5 ms | Unconfirmed / requested |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.3.11 | native | 65 → 41 | 119.75 | 8.899 | 17.502 | 6 | — |
| 1 | 0.3.12 | native | 47 → 27 | 120.17 | 8.787 | 17.319 | 6 | — |
| 1 | 0.3.12 | marked | 51 → 34 | 119.75 | 8.632 | 45.700 | 7 | 9 / 1437 |
| 1 | 0.3.11 | marked | 39 → 51 | 119.08 | 8.672 | 74.888 | 5 | 5 / 1429 |
| 2 | 0.3.12 | native | 85 → 45 | 120.25 | 8.729 | 13.343 | 3 | — |
| 2 | 0.3.11 | native | 57 → 48 | 120.00 | 8.669 | 14.762 | 4 | — |
| 2 | 0.3.11 | marked | 43 → 57 | 111.58 | 8.617 | 801.950 | 6 | 5 / 1339 |
| 2 | 0.3.12 | marked | 40 → 43 | 117.83 | 8.622 | 220.851 | 3 | 8 / 1414 |
| 3 | 0.3.12 | marked | 65 → 70 | 119.92 | 8.720 | 18.998 | 9 | 54 / 1439 |
| 3 | 0.3.12 | native | 48 → 57 | 119.75 | 8.774 | 42.061 | 9 | — |
| 4 | 0.3.12 | marked | 18 → 27 | 120.25 | 8.545 | 13.246 | 1 | 5 / 1443 |
| 4 | 0.3.12 | native | 43 → 24 | 120.17 | 8.650 | 16.601 | 2 | — |

The last two passes used identical application binaries. The final native run
had two long intervals compared with nine in the preceding run. CPU load
also changed. The reader runs only in marked tests, so it cannot explain the
native difference. The last marked run had no deferred maps and never filled
the buffer. The effect of the additional capacity cannot be isolated.
The Windows output measurements cannot establish optical panel delivery.

## Pipeline stages in the candidate

The probe records the clock worker returning, posting a message, the UI
receiving it, GPUI requesting a frame and the renderer entering and returning
from its draw call. Renderer time includes CPU submission and the Present
call. It does not measure optical emission or GPU completion. Merge counts
show ticks that arrived with a UI message already queued.

| Pass | Mode | Max wake gap ms | Merged | Dispatch p95 / max ms | Renderer p95 / max ms |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | native | 10.708 | 1 | 0.431 / 7.510 | 0.239 / 5.674 |
| 1 | marked | 11.968 | 6 | 0.286 / 37.341 | 0.210 / 3.449 |
| 2 | native | 13.265 | 0 | 0.316 / 3.995 | 0.206 / 3.572 |
| 2 | marked | 10.809 | 29 | 0.277 / 212.568 | 0.201 / 5.795 |
| 3 | marked | 18.755 | 1 | 0.281 / 9.836 | 0.246 / 13.431 |
| 3 | native | 41.540 | 0 | 0.396 / 33.926 | 0.214 / 2.585 |
| 4 | marked | 10.805 | 0 | 0.154 / 4.391 | 0.184 / 1.983 |
| 4 | native | 15.835 | 0 | 0.239 / 6.877 | 0.180 / 2.006 |

## Long native intervals in 0.3.12

For each interval the last columns show the longest dispatch and renderer
samples ending inside it. The stages can overlap. A dash means no sample ended there.

| Pass | Callback | Scene | Elapsed s | Gap ms | Wakes | Dispatch ms | Renderer ms |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 16 | Dock | 0.134 | 17.319 | 2 | 7.390 | 0.092 |
| 1 | 481 | Expansion | 4.016 | 15.319 | 1 | 7.056 | 0.116 |
| 1 | 585 | Expansion | 4.883 | 15.285 | 1 | 7.510 | 0.165 |
| 1 | 657 | Expansion | 5.473 | 14.663 | 1 | 6.219 | 0.190 |
| 1 | 1016 | Pages | 8.447 | 12.862 | 1 | 3.062 | 0.133 |
| 1 | 1229 | Pages | 10.225 | 15.796 | 1 | 7.317 | 0.159 |
| 2 | 652 | Expansion | 5.422 | 13.275 | 1 | 0.071 | 0.185 |
| 2 | 1224 | Pages | 10.172 | 13.343 | 1 | 0.085 | 0.177 |
| 2 | 1295 | Pages | 10.763 | 12.717 | 1 | 3.452 | 0.194 |
| 3 | 12 | Dock | 0.103 | 21.581 | 1 | 1.226 | 0.152 |
| 3 | 13 | Dock | 0.120 | 16.685 | 1 | 0.100 | 0.302 |
| 3 | 17 | Dock | 0.183 | 42.061 | 1 | 33.926 | 0.199 |
| 3 | 56 | Dock | 0.512 | 12.958 | 1 | 0.586 | 0.193 |
| 3 | 66 | Dock | 0.595 | 13.055 | 1 | 4.701 | 0.166 |
| 3 | 422 | Dock | 3.563 | 13.976 | 1 | 3.245 | 0.137 |
| 3 | 477 | Expansion | 4.023 | 15.540 | 1 | 7.251 | 0.060 |
| 3 | 637 | Expansion | 5.347 | 14.871 | 1 | 0.547 | 0.103 |
| 3 | 1351 | Pages | 11.288 | 13.858 | 1 | 1.730 | 0.143 |
| 4 | 109 | Dock | 0.908 | 16.601 | 1 | 6.877 | 0.077 |
| 4 | 481 | Expansion | 4.013 | 13.110 | 1 | 4.828 | 0.110 |

## Diagnostic writes and marker visibility

The first two passes still wrote marker diagnostics to redirected standard
error from the UI thread on IDs 20 and 600. The table shows the next
callback interval and the delay to painting each marker. The third pass
removes both writes. These probes are absent from unmarked runs.

| Pass | Version | After 20 ms | Paint 20 ms | After 600 ms | Paint 600 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | 0.3.12 | 45.700 | 44.379 | 31.022 | 30.446 |
| 1 | 0.3.11 | 74.888 | 73.550 | 41.688 | 34.929 |
| 2 | 0.3.11 | 801.950 | 797.598 | 50.033 | 48.899 |
| 2 | 0.3.12 | 220.851 | 220.476 | 40.288 | 39.839 |
| 3 | 0.3.12 | 8.307 | 0.799 | 6.085 | 3.257 |
| 4 | 0.3.12 | 8.364 | 0.656 | 8.300 | 1.008 |

## Marker exceptions after removing synchronous log writes

| Pass | Missing ID | Scene | Callback to paint ms | Next paint ms |
| --- | ---: | --- | ---: | ---: |
| 3 | 481 | Expansion | 10.625 | 10.933 |
| 3 | 600 | Expansion | 3.257 | 3.864 |
| 3 | 721 | Expansion | 2.777 | 4.246 |
| 3 | 843 | Expansion | 1.713 | 1.704 |
| 3 | 1112 | Pages | 1.039 | 8.462 |
| 3 | 1114 | Pages | 0.730 | 8.447 |
| 3 | 1120 | Pages | 2.577 | 8.037 |
| 3 | 1128 | Pages | 3.738 | 7.223 |
| 3 | 1132 | Pages | 1.131 | 8.455 |
| 3 | 1147 | Pages | 0.713 | 7.312 |
| 3 | 1165 | Pages | 1.255 | 7.872 |
| 3 | 1167 | Pages | 0.684 | 8.341 |
| 3 | 1168 | Pages | 0.653 | 8.410 |
| 3 | 1169 | Pages | 0.732 | 8.219 |
| 3 | 1180 | Pages | 0.671 | 8.492 |
| 3 | 1181 | Pages | 0.823 | 8.091 |
| 3 | 1182 | Pages | 0.583 | 8.520 |
| 3 | 1195 | Pages | 3.505 | 4.704 |
| 3 | 1199 | Pages | 1.007 | 8.385 |
| 3 | 1201 | Pages | 0.673 | 8.480 |
| 3 | 1202 | Pages | 0.817 | 10.291 |
| 3 | 1252 | Pages | 1.237 | 7.726 |
| 3 | 1275 | Pages | 0.991 | 8.219 |
| 3 | 1276 | Pages | 0.885 | 8.279 |
| 3 | 1277 | Pages | 0.815 | 8.222 |
| 3 | 1302 | Pages | 2.496 | 6.117 |
| 3 | 1306 | Pages | 0.953 | 10.559 |
| 3 | 1308 | Pages | 1.409 | 13.956 |
| 3 | 1310 | Pages | 1.467 | 7.838 |
| 3 | 1311 | Pages | 0.945 | 8.222 |
| 3 | 1338 | Pages | 1.388 | 1.599 |
| 3 | 1340 | Pages | 2.215 | 3.014 |
| 3 | 1343 | Pages | 0.920 | 8.337 |
| 3 | 1344 | Pages | 0.909 | 8.203 |
| 3 | 1345 | Pages | 0.777 | 8.354 |
| 3 | 1346 | Pages | 0.802 | 8.356 |
| 3 | 1347 | Pages | 0.819 | 8.562 |
| 3 | 1357 | Pages | 0.787 | 9.463 |
| 3 | 1358 | Pages | 1.709 | 7.807 |
| 3 | 1360 | Pages | 1.412 | 8.015 |
| 3 | 1361 | Pages | 1.192 | 8.542 |
| 3 | 1365 | Pages | 0.811 | 8.299 |
| 3 | 1366 | Pages | 0.780 | 8.315 |
| 3 | 1384 | Pages | 1.916 | 1.625 |
| 3 | 1387 | Pages | 0.758 | 8.465 |
| 3 | 1388 | Pages | 0.863 | 8.295 |
| 3 | 1389 | Pages | 0.795 | 8.307 |
| 3 | 1390 | Pages | 0.803 | 8.340 |
| 3 | 1391 | Pages | 0.802 | 8.396 |
| 3 | 1392 | Pages | 0.773 | 8.249 |
| 3 | 1393 | Pages | 0.787 | 8.287 |
| 3 | 1394 | Pages | 0.759 | 8.313 |
| 3 | 1395 | Pages | 0.740 | 8.336 |
| 3 | 1424 | Pages | 0.757 | 8.668 |
| 4 | 481 | Expansion | 5.129 | 8.714 |
| 4 | 601 | Expansion | 2.957 | 4.250 |
| 4 | 604 | Expansion | 7.724 | 3.099 |
| 4 | 722 | Expansion | 2.749 | 4.939 |
| 4 | 843 | Expansion | 2.802 | 4.084 |

## Nonblocking readback

The queue is drained at shutdown. A full queue fails the test instead of silently
dropping samples. The following counts are based on the next decoded ID
after each gap. A shared bracket can contain multiple missing IDs.

| Pass | Unconfirmed | Next observation accumulated updates | Next paint under 4.17 ms | Reader updates with accumulation |
| --- | ---: | ---: | ---: | ---: |
| 3 | 54 | 45 | 5 | 24 |
| 4 | 5 | 0 | 2 | 0 |

[Pass four data](benchmarks/pipeline-0.3.12/readback.json.gz).
Queued samples: 1675, peak depth: 3, deferred maps: 0

During the 42.06 ms native gap on pass three, a message waited 33.93 ms
for dispatch and the clock worker also had a 41.54 ms wake interval.
These intervals overlap. Their durations cannot be added or attributed to a
single cause. Pass three and four did not run the marked reader during native tests.


## Archived 0.3.11 stalls

The 58.24 ms interval began at 11.000 s on the transition into System.
Both expansion runs also had a late callback at index 481. The older traces
lack wake and dispatch events. The timing identifies the transition but
cannot establish the cause. The marked runs are independent captures.

| Pass | Callback | Scene | Start s | End s | Gap ms |
| --- | ---: | --- | ---: | ---: | ---: |
| 1 | 102 | Dock | 0.83319 | 0.84581 | 12.616 |
| 1 | 147 | Dock | 1.20838 | 1.22649 | 18.119 |
| 1 | 481 | Expansion | 4.00085 | 4.02213 | 21.287 |
| 1 | 714 | Expansion | 5.95843 | 5.97186 | 13.430 |
| 1 | 1318 | Pages | 11.00027 | 11.05852 | 58.243 |
| 2 | 33 | Dock | 0.25822 | 0.27412 | 15.901 |
| 2 | 388 | Dock | 3.22506 | 3.23977 | 14.712 |
| 2 | 481 | Expansion | 4.00114 | 4.02005 | 18.909 |
| 2 | 482 | Expansion | 4.02005 | 4.03349 | 13.441 |
| 2 | 600 | Expansion | 5.00861 | 5.02168 | 13.074 |
| 2 | 670 | Expansion | 5.60009 | 5.61475 | 14.663 |
| 2 | 883 | Expansion | 7.38357 | 7.39765 | 14.084 |
| 2 | 953 | Expansion | 7.97526 | 7.99317 | 17.910 |
| 2 | 1237 | Pages | 10.35043 | 10.36515 | 14.725 |

## The twelve archived output IDs

The bracket is the interval between the first observations of the adjacent
IDs. All twelve reached the paint callback. A missing ID can reflect a
coalesced presentation or missed observation. The capture cannot distinguish them.

| Pass | ID | Scene | Callback to paint ms | Next paint ms | Output bracket ms |
| --- | ---: | --- | ---: | ---: | ---: |
| 1 | 138 | Dock | 1.060 | 1.232 | 17.198 |
| 1 | 476 | Expansion | 6.013 | 11.891 | 26.091 |
| 1 | 561 | Expansion | 1.424 | 8.154 | 5.636 |
| 2 | 255 | Dock | 2.275 | 1.375 | 3.339 |
| 2 | 326 | Dock | 1.046 | 9.705 | 4.210 |
| 2 | 397 | Dock | 0.956 | 8.934 | 4.811 |
| 2 | 477 | Expansion | 8.902 | 15.246 | 34.608 |
| 2 | 714 | Expansion | 3.018 | 7.719 | 16.834 |
| 2 | 717 | Expansion | 3.011 | 7.899 | 9.009 |
| 2 | 888 | Expansion | 9.527 | 3.199 | 12.844 |
| 2 | 1102 | Pages | 0.741 | 5.632 | 4.470 |
| 2 | 1387 | Pages | 1.017 | 5.880 | 3.204 |

IDs 476 and 477 crossed the expansion boundary in separate runs. IDs 477
and 888 took more than one 120 Hz period to reach paint. IDs 138, 255 and
888 were followed by another paint within half a period. These sets overlap.

Replay the [new traces](benchmarks/pipeline-0.3.12/runs.json.gz) and
[archived records](benchmarks/clock-0.3.11/runs.json.gz) with
`python scripts/pipeline-report.py`. See [release checks](RELEASING.md).
