"""Audit the 26 prior callbacks and all nine missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("planner-0.3.35")
print("""# World Time timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship335-new{i}.native"]
    for k,dt,phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = {}
        for q,name in r["events"]:
            if a < q <= b:
                stages.setdefault(name, (q-a)/10000)
        assert (100 <= phase < 120) == (k != 1134)
        late.append(k)
        end = next((q-a)/10000 for q,name in r["events"] if a < q <= b and name in ("signaled","posted") and (q-a)/10000 >= stages["wake"])
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {stages['wake']:.3f} | {end:.3f} | {stages['dequeue']:.3f} | {stages['returned']:.3f} |")
assert late == [5,76,147,361,503,788,860,931,1073,1134,1358,86,157,228,300,370,441,584,726,798,869,940,1011,1082,1153,1294]
print("""
Of 26 delays, 25 ended within the 100–120 ms band of a 593.75 ms
period. In 24 cases the first wake was already over budget. At 157 the
worker woke after 19.515 ms of a 19.600 ms interval. At 1134 the event
was received 4.799 ms after signaling. At 584 the signal completed at
12.595 ms and receipt followed at 16.179 ms. The timestamps include
scheduling and cannot isolate a particular driver.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship335-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows] == [74,499,571,643,666,1070,1140,1283,1426]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    assert (100<=phase<120)==(k not in (666,1140)) and count==1
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All nine reached paint. Seven reached paint within the scheduler band.
ID 499 took 9.692 ms to reach paint. IDs 74, 571 and 643 were followed
by another paint within 2.5 ms. Each successor reported one accumulated
update. This does not establish physical scanout.

## Clock worker

During sustained high refresh the dedicated compositor clock worker
requests high priority relative to its Playback task. The UI policy,
clock source, and 12.5 ms measurement threshold remain unchanged.
The high priority column counts successful requests.
""")
archive = load("world-0.3.36")
runs = archive["controls"]
assert set(runs) == {f"{m} / {n}" for m in ("adaptive","queue","event") for n in (1,2)}
print("""## 60 Hz control on a private desktop

The 60 Hz runs do not establish the effect of the fast-display policy.
Pass 1 preceded a date-line label adjustment. Pass 2 used the final candidate.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |""")
for mode, row in runs.items():
    assert row["hz"]==60
    print(f"| {mode} | {row['intervals']} | {row['late']} | {row['peak_ns']/1e6:.3f} | {row['p95_ns']/1e6:.3f} |")

runs = archive["fast"]
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.35 adaptive"), ("new", "0.3.36 adaptive"),
                    ("queue", "0.3.36 queue"), ("event", "0.3.36 event")]:
    pair = [runs[f"ship336-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship336-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship336-old1.native" if mode == "old" else "ship336-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == (mode != "queue")
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    multi = sum(isinstance(n,int) and n > 1 for *_, n in missing)
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} | {multi} |")

print("""
## New adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"ship336-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## New adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["ship336-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
## Run conditions

| Pass | CPU before / after | Median blank ms | First 12 wide Island intervals peak ms |
| --- | ---: | ---: | ---: |""")
for name, r in runs.items():
    ticks = r["ticks"]
    start = next(i for i,t in enumerate(ticks) if t[0] == 1)
    peak = max((b[1]-a[1])/1e6 for a,b in zip(ticks[start:start+12], ticks[start+1:start+13]))
    print(f"| {name} | {r['host']['before']} / {r['host']['after']} | {median(r['blanks']):.3f} | {peak:.3f} |")
print("""
## Event delivery

| Pass | High priority | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('clock-high')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

The adaptive candidate had eight late intervals already over budget at
first wake versus eleven on the paired baseline. Its maximum occurred
at ID 145 in pass one. The signal completed at 12.032 ms. A second wake
merged before the UI received the event at 24.535 ms. The callback
interval was 24.571 ms. The first wide Island opening exceeded the
limit in pass one but stayed below it in pass two.

The separate marked pass missed 22 IDs, six followed by multiple
accumulated updates. CPU load was 100% at both ends of that pass.
The paired baseline missed 15. No physical scanout claim is possible.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/world-timing.py`.""")
