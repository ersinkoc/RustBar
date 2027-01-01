"""Audit the eight prior callbacks and all five missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("work-sets-0.3.32")
print("""# Screen Time timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship332-new{i}.native"]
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
assert late == [117,186,329,685,899,1129,1200,1414]
print("""
IDs 117, 186, 685, 1129 and 1414 exceeded 12.5 ms by first wake.
IDs 329, 899 and 1200 received their events 1.63, 5.63 and 5.30 ms
after signaling. At 117 a previous signal completed inside the same
interval. The table pairs completion with the first wake in the interval.
The eight callbacks ended in the same 20 ms band of a 593.75 ms period.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship332-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows] == [481,685,756,899,1326]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    assert (100<=phase<120)==(k in (685,756,899)) and count==1
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All five reached paint. ID 481 coincided with the wide Island transition,
with a 21.836 ms gap in the reader. IDs 685, 756 and 899 reached paint
within the scheduler band. ID 1326 was just before it at 98.992 ms.
Each next sample reported a single update. These observations cannot
verify physical scanout or distinguish every missed read from a dropped frame.

## Scheduling change

The compositor wait worker requests the Windows Playback scheduling
profile after sustained high refresh. The UI thread does not join that
profile. The registration is released on sustained slow or failed waits
and when the worker exits. The 12.5 ms threshold is unchanged.
""")

runs = load("screen-time-0.3.33")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue and event each recorded zero.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.32 adaptive"), ("new", "0.3.33 adaptive"),
                    ("queue", "0.3.33 queue"), ("event", "0.3.33 event")]:
    pair = [runs[f"ship333-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship333-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship333-old1.native" if mode == "old" else "ship333-new1.native"]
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
    r = runs[f"ship333-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship333-new1.marked"]):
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

| Pass | Playback registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('playback')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

All nine adaptive delays ended inside the original scheduler band.
Only 284 and 1139 exceeded the threshold by first wake. In pass one
ID 675 waited 8.155 ms between signal and receipt. At 1244 the signal
completed at 9.091 ms and the UI received it at 19.503 ms. Both intervals
included a retained event and another compositor wake. The peak and
unseen count increased even though the paired late count fell. Neither
wide Island opening exceeded the limit in its first 12 intervals.
All nine missing markers reached paint. IDs 14, 512, 583 and 654 did so
inside the band. Each successor had a single accumulated update.

Both 4K displays returned to 60 Hz. Live passes have different CPU
loads and are not sufficient to establish causation.

Replay the archived measurements with `python -X utf8 scripts/screen-time-timing.py`.""")
