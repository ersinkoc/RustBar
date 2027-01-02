"""Audit the eight prior callbacks and all ten missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("smart-0.3.41")["fast"]
print("""# RustBar Drop timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"clock341-old{i}.native"]
    for k,dt,phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = {}
        for q,name in r["events"]:
            if a < q <= b:
                stages.setdefault(name, (q-a)/10000)
        late.append((k,phase,stages["wake"]))
        end = next(((q-a)/10000 for q,name in r["events"] if a < q <= b and name in ("signaled","posted") and (q-a)/10000 >= stages["wake"]), None)
        receipt = stages.get("event",stages.get("dequeue"))
        def fmt(t):
            return "—" if t is None else f"{t:.3f}"
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {stages['wake']:.3f} | {fmt(end)} | {fmt(receipt)} | {fmt(stages.get('returned'))} |")
assert [k for k,_,_ in late]==[647,718,860,1003,1145,1430,137,920]
assert all(100<=p<120 for _,p,_ in late)
assert sum(w>12.5 for _,_,w in late)==2
print("""
The shipping Playback repeat had eight delays. All ended in the
recurring 100–120 ms band of a 593.75 ms period. Only 647 and 860
exceeded the limit on first wake. At ID 647 the worker woke at
14.312 ms and completed signaling at 19.193 ms. At 1145 it woke at
9.474 ms but did not complete signaling until 15.133 ms. At 1430 the
signal completed at 10.800 ms and receipt followed at 16.245 ms.
These timestamps include time spent descheduled.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["clock341-old1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[54,125,482,552,623,837,1121,1191,1263,1335]
assert [k for k,*_,n in rows if n>1]==[623]
assert sum(100<=paint[k]%5937500/10000<120 for k,*_ in rows)==9
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All ten IDs reached paint. Nine had paint stamps within the recurring
band. IDs 552, 623 and 1263 were followed by another paint in under
two milliseconds. ID 1191 had the longest output gap at 15.704 ms.
Only the successor to 623 reported two accumulated updates. Output
sampling does not establish physical scanout.

## Worker and UI delivery

The experiment tested the application UI joining the clock worker's Playback task during
sustained motion. Each thread releases its registration separately.
The original queue and event paths and 12.5 ms threshold remain available.
""")
archive = load("drop-0.3.42")
controls = archive["controls"]
assert set(controls) == {"adaptive","event","queue"}
print("""## Experimental private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |""")
for mode, row in controls.items():
    assert row["hz"]==60
    print(f"| {mode} | {row['intervals']} | {row['late']} | {row['peak_ns']/1e6:.3f} | {row['p95_ns']/1e6:.3f} |")
runs = archive["fast"]
assert len(runs) == 24
assert len({r["host"]["binary"] for r in runs.values()}) == 3
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

The first series tested shared scheduling with three delivery modes.
The second repeated the adaptive comparison with reversed version order.
The third tested the shipping build after removing shared scheduling.
Each mode ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for prefix,mode,label in [
    ("ship342","old","0.3.41 adaptive"),("ship342","new","0.3.42 experimental adaptive"),
    ("ship342","queue","0.3.42 queue"),("ship342","event","0.3.42 event"),
    ("repeat342","old","0.3.41 repeat"),("repeat342","new","0.3.42 experimental repeat"),
    ("final342","old","0.3.41 final control"),("final342","new","0.3.42 shipping")
]:
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship342-old1.native" if mode == "old" else ("final342-new1.native" if prefix=="final342" else "ship342-new1.native")]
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
## Experimental adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"ship342-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Experimental adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["ship342-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
## Experimental repeat callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"repeat342-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Experimental repeat missing markers

A continuous group of missing IDs shares one output gap. Repeated gap
values in the table are not additive.

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["repeat342-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
## Shipping adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"final342-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Shipping adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["final342-new1.marked"]):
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

| Pass | Shared registrations | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('shared-playback')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

The shared scheduling experiment had 18 delays versus 19 in its
first comparison and 16 versus 20 on repeat. In the repeated marked
run, IDs 198 through 467 were absent from the decoded output, a gap
of 2,259.949 ms. The reader still produced samples without valid IDs.
Two intervals in that marked run exceeded 55 ms. The 329 missing IDs
do not establish 329 physical drops. The registration experiment was
removed. The release uses separate Playback registrations.

The shipping binary had 25 late intervals, all inside the recurring
band. Ten were late on first wake. At ID 1036 in the first run the
worker woke at 8.544 ms and finished signaling at 12.709 ms. The UI
received the event at 21.784 ms. At ID 172 in pass two the previous
draw returned at 18.527 ms.

The final marked run decoded 1,421 of 1,437 IDs including both
endpoints. ID 842 took 18.060 ms to reach paint. Three successors
had multiple accumulated updates. The paired 0.3.41 control had fewer
delays and unseen markers. CPU load reached 100 percent in the new
build's tests. The cause of the regression remains unresolved.

The tests ran with Drop closed. Both 4K monitors returned to 60 Hz.
Replay with `python -X utf8 scripts/drop-timing.py`.""")
