"""Audit the six prior callbacks and all three missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("controls-0.3.31")
print("""# Work Sets timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship331-new{i}.native"]
    for k,dt,phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = {}
        for q,name in r["events"]:
            if a < q <= b:
                stages.setdefault(name, (q-a)/10000)
        assert 100 <= phase < 120
        late.append(k)
        end = stages.get("signaled",stages.get("posted"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {stages['wake']:.3f} | {end:.3f} | {stages['dequeue']:.3f} | {stages['returned']:.3f} |")
assert late == [287,358,501,999,1142,131]
print("""
IDs 501, 999 and 131 exceeded the deadline by first wake. Event delivery
took 4.072 ms at 287 and 1.575 ms at 358. At 1142 the previous draw
returned at 14.209 ms. Posting took 2.030 ms and overlapped rendering.
These spans include scheduling. They do not identify a single driver.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship331-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows] == [503,870,1358]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    assert (100<=phase<120)==(k!=870) and count==1
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All three reached paint. IDs 503 and 1358 were painted in the scheduler
band and followed by another paint within 5 ms. ID 870 was outside that
band, with a 17.127 ms gap between surrounding output samples. Each first
successor reported one update. This cannot prove physical scanout.

## Clock change

A single rendering window can now receive the compositor event during
its draw call. After checking pending input the message pump checks for
an already offered tick before waiting. A second unclaimed tick during
drawing can still transfer to the queue. Multiple windows continue to
use the queue. There are no synthetic ticks or threshold changes.
""")

runs = load("work-sets-0.3.32")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and two late callbacks.
Queue and event each recorded one.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.31 adaptive"), ("new", "0.3.32 adaptive"),
                    ("queue", "0.3.32 queue"), ("event", "0.3.32 event")]:
    pair = [runs[f"ship332-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship332-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship332-old1.native" if mode == "old" else "ship332-new1.native"]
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
    r = runs[f"ship332-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship332-new1.marked"]):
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

| Pass | Early claim checks | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('prearmed')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

Five of the eight late adaptive callbacks were already over budget at
first wake. All eight ended in the 100–120 ms scheduler band. Each adaptive
native pass saw just one early claim check including warm-up. The new
path alone cannot explain the difference between the two builds.
Both builds produced more gaps than in the previous session. The five
new unseen IDs reached paint, and each next output reported one update.
The test restored both 4K displays to 60 Hz.

Replay the archived measurements with `python -X utf8 scripts/work-sets-timing.py`.""")
