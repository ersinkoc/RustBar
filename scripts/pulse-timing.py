"""Audit the nine prior callbacks and all nine missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("screen-time-0.3.33")
print("""# System Pulse timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship333-new{i}.native"]
    for k,dt,phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = {}
        for q,name in r["events"]:
            if a < q <= b:
                stages.setdefault(name, (q-a)/10000)
        assert 100 <= phase < 120
        late.append(k)
        end = next((q-a)/10000 for q,name in r["events"] if a < q <= b and name in ("signaled","posted") and (q-a)/10000 >= stages["wake"])
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {stages['wake']:.3f} | {end:.3f} | {stages['dequeue']:.3f} | {stages['returned']:.3f} |")
assert late == [391,675,1244,213,284,783,854,1139,1423]
print("""
IDs 284 and 1139 exceeded the threshold by first wake. IDs 675 and
1244 took 8.155 and 10.412 ms from signal completion to event receipt.
Both retained a pending event across another wake. ID 213 reached dequeue
at 12.495 ms but exceeded the limit by the callback. These timings include
scheduling and cannot establish a single driver cause.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship333-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows] == [14,155,368,426,440,512,583,654,725]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    assert (100<=phase<120)==(k in (14,512,583,654)) and count==1
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All nine reached paint. IDs 14, 512, 583 and 654 reached paint inside
the scheduler band. ID 368 had the longest gap between surrounding
captures at 16.972 ms. IDs 583 and 654 were followed by another paint
within 3.5 ms. Each successor reported one accumulated update. This
does not establish physical scanout.

## Scheduling change

The UI thread requests the Windows Playback profile after sustained
rapid dock motion. It releases the registration at rest. The worker
keeps its existing profile. The 12.5 ms threshold is unchanged.
""")
runs = load("pulse-0.3.34")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue and event each recorded one late interval.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.33 adaptive"), ("new", "0.3.34 adaptive"),
                    ("queue", "0.3.34 queue"), ("event", "0.3.34 event")]:
    pair = [runs[f"ship334-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship334-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship334-old1.native" if mode == "old" else "ship334-new1.native"]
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
    r = runs[f"ship334-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship334-new1.marked"]):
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

| Pass | Worker registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('playback')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

All eight late adaptive callbacks ended in the scheduler band. Five
were over budget by first wake. The peak at 482 in pass one followed
the first wide Island request. Signal completion at 10.253 ms overlapped
drawing, which returned at 16.070 ms. The queue fallback posted at
17.294 ms and was dequeued at 19.115 ms. The second pass peaked at
8.380 ms over the same opening sequence. Nine IDs were unseen in the
marked pass. All reached paint. A single update followed each one.
Registration counts in the table are for the clock worker only.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/pulse-timing.py`.""")
