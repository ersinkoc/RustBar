'''Reproduce the Windows service crossover and scheduling-hint comparison.'''
from pathlib import Path
import csv
import gzip
import json
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs" / "benchmarks"
here = base / "governor-0.3.18"
old = json.loads(gzip.decompress((base / "scheduler-0.3.17/runs.json.gz").read_bytes()))
runs = json.loads(gzip.decompress((here / "runs.json.gz").read_bytes()))
print('''# 120 Hz scheduling experiments

The earlier [Windows stack sample](SCHEDULER.md) established the quantum-end path. In the same trace, one thread called NtSetInformationJobObject during one scheduling-group insertion and two CPU-rate changes. Its process and thread matched a local CPU governor service that started before the trace. Those three samples alone cannot attribute a recurring kernel transition to the caller. The trace and identifiers remain private.

## Service crossover

On the same Windows boot, the same RustBar visual-test executable ran before a supervised service stop, during the stop and after restart. The stop lasted about 46 seconds. The installed dock stayed open. The primary display stayed at 60 Hz. The secondary ran at 3840 × 2160 and 120 Hz during measurements and returned to 60 Hz. No configuration changes were made to the governor. This test does not remove previously created Windows jobs.

The [independent probe](../scripts/clock-control.cpp) samples 16 logical processors in 40 ms windows around 110 ms in the previously identified 593.75 ms period, then again half a period later. The table shows the median of the largest counter gaps per processor per window over 16 periods. A zero-length missed window is counted separately.

| Service | Predicted ms | Control ms | Missed windows |
| --- | ---: | ---: | ---: |''')
states = ("before", "off", "restored")
for state in states:
    with (here / (state + ".csv")).open() as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == 512
    samples = []
    skipped = 0
    for side in ("predicted", "control"):
        group = [r for r in rows if r["window"] == side]
        assert {(int(r["cpu"]), int(r["round"])) for r in group} == {
            (i, j) for i in range(0, 32, 2) for j in range(16)}
        gaps = [int(r["max_gap"]) / 10000 for r in group if int(r["max_gap"])]
        skipped += len(group) - len(gaps)
        samples.append(median(gaps))
    print(f"| {state} | {samples[0]:.3f} | {samples[1]:.3f} | {skipped} |")

print('''
The excess gap persisted while the service was stopped. Active calls by this service are not necessary for the observed timing pattern in this session. The experiment cannot rule out effects of existing scheduling groups or uncontrolled background load.

## Frame timing

The first six passes are the service crossover. A separate comparison used a preferred processor for the compositor wait thread based on the UI processor at launch. This hint does not pin threads. A and B reverse the native run order. The hint gave conflicting results and was removed. The final comparison ran 0.3.17 then 0.3.18 for native timing and reversed the order for the marked passes. The previously installed dock was no longer open. The 0.3.18 motion clock limits repayment of deferred spring time after consecutive stalls. It does not change the measured callback timestamps. Each pass lasts 12 seconds. The late threshold remains 12.5 ms. Phase uses the original 100–120 ms band and this boot's 10 MHz counter. Marked runs use Desktop Duplication and have their own timing distribution.

| Pass | Mode | Calls | p95 ms | Peak ms | Late | In band | Unseen | CPU % before/after |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |''')
assert len({r["ticks"][0][2] for r in runs}) == len(runs)
assert { (r["state"],r["mode"]) for r in runs } == {
    (s,m) for m in ("native","marked") for s in (*states,"hintA","stockA","baseline318","release318")
} | {("hintB","native"),("stockB","native")}
assert len(runs) == 16
stock = runs[0]["host"]["binary"]
assert len({r["host"]["binary"] for r in runs}) == 4
for r in runs:
    state = r["state"]
    if state == "baseline318":
        assert r["host"]["binary"] == old[-1]["host"]["binary"]
    elif state != "release318":
        assert (r["host"]["binary"] != stock) == state.startswith("hint")
    label = {"baseline318":"0.3.17 repeat","release318":"0.3.18 final"}.get(state,state)
    host = r["host"]
    load = f'{host["before"]}/{host["after"]}' if "before" in host else "—"
    if state in states:
        assert r["host"]["service"] == ("Stopped" if state == "off" else "Running")
    ticks = r["ticks"]
    assert 11.9e9 < ticks[-1][1] < 12e9
    gaps = [(b[1]-a[1])/1e6 for a,b in zip(ticks,ticks[1:])]
    assert min(gaps) > 0
    late = [t for t,g in zip(ticks[1:],gaps) if g>12.5]
    inside = sum(100 <= t[2] % 5937500 / 10000 < 120 for t in late)
    unseen = "—"
    if r["mode"] == "marked":
        paint = dict(reversed(r["paint"]))
        assert sorted(paint) == list(range(1,len(ticks)+1))
        observed = {i for q,n,i in r["output"] if i}
        assert observed and observed <= paint.keys()
        unseen = len(paint.keys() - observed)
    print(f'| {label} | {r["mode"]} | {len(ticks)} | {sorted(gaps)[int(.95*len(gaps))]:.2f} | {max(gaps):.2f} | {len(late)} | {inside} | {unseen} | {load} |')

print('''
CPU readings are snapshots at the ends of each test, not a controlled workload. Changes in callback counts cannot be attributed to the animation code. The comparison does not certify zero stalls.

## Four missing output markers from 0.3.17

Times are in milliseconds. Each missing ID had a paint record. Negative offsets mean paint preceded the last output timestamp that still showed its predecessor. The final column is the accumulated desktop update count for the first observed successor.

| ID | Paint minus previous output | Next paint interval | Output gap | Accumulated |
| --- | ---: | ---: | ---: | ---: |''')
r, = [r for r in old if r["run"]==4 and r["mode"]=="marked"]
paint = dict(reversed(r["paint"]))
observed = [(q,n,i) for q,n,i in r["output"] if i]
missing = sorted(paint.keys() - {i for _,_,i in observed})
assert missing == [480,500,785,1213]
for k in missing:
    prev = next(q for q,n,i in reversed(observed) if i == k-1)
    after,count,_ = next(row for row in observed if row[2] == k+1)
    print(f"| {k} | {(paint[k]-prev)/10000:.2f} | {(paint[k+1]-paint[k])/10000:.2f} | {(after-prev)/10000:.2f} | {count} |")
print('''
For 480 and 1213 both paints occurred before the previous output timestamp. For 500 and 785 the two paints fell between output timestamps. Each successor reports one update. No double accumulation was recorded there. Neither paint nor an output sample proves physical scanout.

Replay with `python -X utf8 scripts/governor-report.py`. The replay only reads archive files.''')
