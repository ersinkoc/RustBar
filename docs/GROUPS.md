# CPU rate control and 120 Hz rendering

## Processor timing

The [earlier crossover](GOVERNOR.md) found the same 593.75 ms pattern with the local governor stopped. The new [probe](../scripts/clock-control.cpp) leaves the service running. Each process creates eight unnamed Windows jobs. The three configurations test distinct questions.

- **plain** leaves all eight jobs empty and unconfigured.
- **capped** enables [CPU rate control](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_cpu_rate_control_information) at 100% on all eight empty jobs.
- **self** enables the same rate on one job and assigns only the disposable probe process to it. The other seven are empty.

Each requested rate is read back. No unrelated process is assigned or throttled. These tests vary job policies, not the number of physical cores or Windows processor groups. They cannot clear pre-existing system scheduling groups. A 100% setting tests participation without deliberately imposing a smaller budget.

On 16 logical processors, each of 16 periods has two 40 ms windows. One is centered at the previously identified phase of 110 ms and the other half a period later. Each window records the longest gap in a counter polling loop. The table shows medians of nonempty windows. Missed windows stay in the archive. The first timer wait now allows two seconds because aligning to the initial window can exceed one second. Incomplete pilot runs are excluded.

| Pass | Jobs | Predicted ms | Control ms | Missed windows |
| ---: | --- | ---: | ---: | ---: |
| 1 | plain | 2.777 | 0.707 | 2 |
| 2 | capped | 2.198 | 0.565 | 3 |
| 3 | self | 3.092 | 0.590 | 3 |
| 4 | self | 2.346 | 0.633 | 2 |
| 5 | capped | 3.391 | 0.767 | 3 |
| 6 | plain | 3.503 | 0.849 | 3 |

The excess gap occurred in every pass. Adding eight configured empty jobs did not consistently enlarge it. Assigning the probe to a rate-controlled job did not eliminate it. The experiment does not identify a unique source for the recurring scheduler event.

## Drawing at 120 deadlines per second

These measurements use an isolated desktop, six pinned icons and the existing motion benchmark. Each pass schedules 480 steps each for dock magnification, Island resizing and page changes. The test deliberately requests a draw at each deadline. It does not measure native display callbacks or physical scanout. CPU contention can affect both timer wake and drawing. Reversing the order helps expose drift.

| Pass | Version | Draws | Missed slots | Median draw ms | p95 draw ms | Draws over 8.33 ms |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.3.18 | 1440 | 0 | 0.958 | 1.613 | 0 |
| 2 | 0.3.19 | 1440 | 0 | 1.024 | 1.599 | 0 |
| 3 | 0.3.19 | 1440 | 0 | 1.063 | 1.827 | 0 |
| 4 | 0.3.18 | 1440 | 0 | 1.201 | 1.970 | 1 |

Across the two 0.3.19 passes all 2,880 requested steps were drawn. Neither pass exceeded the draw budget. Both older runs also drew all requested steps. These numbers do not establish an improvement in native 120 Hz delivery.

## Single-display clock pilot

A 60 Hz pilot compared the previous compositor clock with a temporary per-output vertical blank wait. This experiment ran before the rendering changes. It used the same six-pin native animation and a 25 ms threshold. The wait increased the maximum interval in the pilot and was removed. The shipping build retains the bounded compositor clock.

| Clock | Calls | Median blank ms | Peak interval ms | Above 25 ms |
| --- | ---: | ---: | ---: | ---: |
| 0.3.18 compositor | 720 | 16.668 | 28.011 | 2 |
| Experimental output wait | 719 | 16.666 | 41.886 | 1 |

## Unchanged 60 Hz desktop

The final comparison used one 3840 × 2160 display at its current 60 Hz. Both visual builds used the compositor clock. The native run measures callback time. A separate marked run adds an ID to the dock and samples it through Desktop Duplication. The threshold is 1.5 refresh intervals. A missing ID does not prove a physical drop.

| Version | Mode | Calls | Peak ms | Above 25 ms | Unseen IDs |
| --- | --- | ---: | ---: | ---: | ---: |
| 0.3.18 | native | 720 | 27.668 | 1 | — |
| 0.3.18 | marked | 720 | 24.534 | 0 | 1 |
| 0.3.19 | native | 720 | 26.456 | 2 | — |
| 0.3.19 | marked | 720 | 25.444 | 2 | 0 |

Replay the [archived measurements](benchmarks/groups-0.3.19/runs.json.gz) with `python -X utf8 scripts/groups-report.py`. See [the prior native 120 Hz results](GOVERNOR.md).
