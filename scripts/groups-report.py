"""Replay the clock crossover and fixed-deadline drawing tests offline."""
import gzip
import json
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs/benchmarks/groups-0.3.19"
data = json.loads(gzip.decompress((base / "runs.json.gz").read_bytes()))
print("""# CPU rate control and 120 Hz rendering

## Processor timing

The [earlier crossover](GOVERNOR.md) found the same 593.75 ms pattern with the local governor stopped. The new [probe](../scripts/clock-control.cpp) leaves the service running. Each process creates eight unnamed Windows jobs. The three configurations test distinct questions.

- **plain** leaves all eight jobs empty and unconfigured.
- **capped** enables [CPU rate control](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_cpu_rate_control_information) at 100% on all eight empty jobs.
- **self** enables the same rate on one job and assigns only the disposable probe process to it. The other seven are empty.

Each requested rate is read back. No unrelated process is assigned or throttled. These tests vary job policies, not the number of physical cores or Windows processor groups. They cannot clear pre-existing system scheduling groups. A 100% setting tests participation without deliberately imposing a smaller budget.

On 16 logical processors, each of 16 periods has two 40 ms windows. One is centered at the previously identified phase of 110 ms and the other half a period later. Each window records the longest gap in a counter polling loop. The table shows medians of nonempty windows. Missed windows stay in the archive. The first timer wait now allows two seconds because aligning to the initial window can exceed one second. Incomplete pilot runs are excluded.

| Pass | Jobs | Predicted ms | Control ms | Missed windows |
| ---: | --- | ---: | ---: | ---: |""")
for i, mode in enumerate(["plain","capped","self","self","capped","plain"],1):
    rows = data["probes"][f"{i}-{mode}"]
    assert len(rows)==512
    samples = []
    missed = 0
    for side in ("predicted","control"):
        group = [r for r in rows if r[2]==side]
        assert {(r[0],r[1]) for r in group} == {(i,n) for i in range(0,32,2) for n in range(16)}
        gaps = []
        for cpu,n,window,start,stop,delta,end in group:
            if not delta:
                assert start==stop and end==0
                missed += 1
                continue
            assert start <= end-delta < end <= stop
            gaps.append(delta/10000)
        samples.append(median(gaps))
    print(f"| {i} | {mode} | {samples[0]:.3f} | {samples[1]:.3f} | {missed} |")

print("""
The excess gap occurred in every pass. Adding eight configured empty jobs did not consistently enlarge it. Assigning the probe to a rate-controlled job did not eliminate it. The experiment does not identify a unique source for the recurring scheduler event.

## Drawing at 120 deadlines per second

These measurements use an isolated desktop, six pinned icons and the existing motion benchmark. Each pass schedules 480 steps each for dock magnification, Island resizing and page changes. The test deliberately requests a draw at each deadline. It does not measure native display callbacks or physical scanout. CPU contention can affect both timer wake and drawing. Reversing the order helps expose drift.

| Pass | Version | Draws | Missed slots | Median draw ms | p95 draw ms | Draws over 8.33 ms |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |""")
for i, version in enumerate(["318","319","319","318"],1):
    rows = data["motion"][f"{i}-{version}"]
    assert len(rows) == len({(p,s) for p,s,*_ in rows})
    assert {p for p,*_ in rows} == {0,1,2}
    assert all(0<=s<480 and 0<=wake<=start and draw>=0 for p,s,start,draw,wake in rows)
    d = sorted(draw/1e6 for p,s,start,draw,wake in rows)
    print(f"| {i} | 0.3.{version[1:]} | {len(d)} | {1440-len(d)} | {median(d):.3f} | {d[int(.95*len(d))]:.3f} | {sum(t>1000/120 for t in d)} |")
print("""
Across the two 0.3.19 passes all 2,880 requested steps were drawn. Neither pass exceeded the draw budget. Both older runs also drew all requested steps. These numbers do not establish an improvement in native 120 Hz delivery.

## Single-display clock pilot

A 60 Hz pilot compared the previous compositor clock with a temporary per-output vertical blank wait. This experiment ran before the rendering changes. It used the same six-pin native animation and a 25 ms threshold. The wait increased the maximum interval in the pilot and was removed. The shipping build retains the bounded compositor clock.

| Clock | Calls | Median blank ms | Peak interval ms | Above 25 ms |
| --- | ---: | ---: | ---: | ---: |""")
for name, label in [("318-release","0.3.18 compositor"),("319-vblank","Experimental output wait")]:
    r = data["pilot"][name]
    assert bool(r["vblank"]) == (name == "319-vblank")
    ticks = r["ticks"]
    gaps = [(b[1]-a[1])/1e6 for a,b in zip(ticks,ticks[1:])]
    assert min(gaps)>0 and 11.9e9 < ticks[-1][1] < 12e9
    print(f"| {label} | {len(ticks)} | {median(r['blanks']):.3f} | {max(gaps):.3f} | {sum(g>25 for g in gaps)} |")
print("""
## Unchanged 60 Hz desktop

The final comparison used one 3840 × 2160 display at its current 60 Hz. Both visual builds used the compositor clock. The native run measures callback time. A separate marked run adds an ID to the dock and samples it through Desktop Duplication. The threshold is 1.5 refresh intervals. A missing ID does not prove a physical drop.

| Version | Mode | Calls | Peak ms | Above 25 ms | Unseen IDs |
| --- | --- | ---: | ---: | ---: | ---: |""")
for version in ["318","319"]:
    for mode in ["native","marked"]:
        r = data["control60"][version+"-release."+mode]
        t = r["ticks"]
        assert not r["vblank"] and 15 < median(r["blanks"]) < 18
        assert 11.9e9 < t[-1][1] < 12e9
        gaps = [(b[1]-a[1])/1e6 for a,b in zip(t,t[1:])]
        assert min(gaps)>0
        unseen = "—"
        if mode=="marked":
            ids = {i for i,q in r["paint"]}
            assert ids == set(range(1,len(t)+1))
            output = {i for q,n,i in r["output"] if i}
            assert output and output <= ids
            unseen = len(ids-output)
        print(f"| 0.3.{version[1:]} | {mode} | {len(t)} | {max(gaps):.3f} | {sum(g>25 for g in gaps)} | {unseen} |")
print("""
Replay the [archived measurements](benchmarks/groups-0.3.19/runs.json.gz) with `python -X utf8 scripts/groups-report.py`. See [the prior native 120 Hz results](GOVERNOR.md).""")
