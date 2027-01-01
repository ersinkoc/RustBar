"""Audit the seven prior callbacks and all seven missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("utilities-0.3.37")["fast"]
print("""# Reminder timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"final337-new{i}.native"]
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
assert [k for k,_,_ in late]==[218,788,288,787,1001,1214,1427]
assert all(100<=p<120 for _,p,_ in late)
assert sum(w>12.5 for _,_,w in late)==3
print("""
All seven callbacks ended within the 100–120 ms band of a 593.75 ms
period. IDs 218, 288 and 1427 were late on first wake. The longest
interval was ID 787. The previous draw returned at 1.308 ms. The worker
woke at 9.472 ms and finished signaling at 11.021 ms. A second offer
merged before receipt at 18.913 ms. This isolates a delivery gap but
does not identify a driver or prove physical frame loss.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["final337-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[294,508,792,863,934,1248,1290]
assert all(n==1 for *_,n in rows)
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All seven IDs reached paint. IDs 508 and 863 took over 8 ms to get
there and were followed by another paint within 2.3 ms. ID 1290 was
also followed within 2.1 ms. Each successor reported one accumulated
update. Output sampling cannot establish physical scanout.

## Draw handoff

An offer during a draw can be claimed before the UI sleeps. Skip the
kernel signal when the UI is still rendering outside its wait. Ordering
the readiness and waiter checks prevents a missed wake. A waiting UI
still receives an event. The late threshold remains 12.5 ms.
""")
archive = load("reminders-0.3.38")
controls = archive["controls"]
assert set(controls) == {"adaptive","event","queue"}
print("""## Private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |""")
for mode, row in controls.items():
    assert row["hz"]==60
    print(f"| {mode} | {row['intervals']} | {row['late']} | {row['peak_ns']/1e6:.3f} | {row['p95_ns']/1e6:.3f} |")
runs = archive["fast"]
assert len(runs) == 14
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old","0.3.37 adaptive"),("new","0.3.38 adaptive"),
                    ("queue","0.3.38 queue"),("event","0.3.38 event")]:
    prefix = "ship338"
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship338-old1.native" if mode == "old" else f"{prefix}-new1.native"]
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
## Final adaptive callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"ship338-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## First adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["ship338-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
## Adaptive output coverage

The retry ran in reverse version order with the reader launched before
the 650 ms settling delay. Negative offsets indicate a sample before
first paint. Unseen counts include every ID absent from the sample.

| Pass | First sample minus first paint ms | First ID | Last ID | Painted | Unseen | Unseen inside sampled range |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode in ("old","new"):
    for n in (1,2):
        name=f"ship338-{mode}{n}.marked"
        r=runs[name]
        assert r["host"]["binary"] == runs[f"ship338-{mode}1.native"]["host"]["binary"]
        ids=[i for _,_,i in r["output"] if i]
        offset=(r["output"][0][0]-r["paint"][0][1])/10000
        missed=list(markers(r))
        inside=sum(min(ids)<k<max(ids) for k,*_ in missed)
        if n==2:
            assert offset<0 and min(ids)==1 and max(ids)==len(r["paint"])
        print(f"| {name} | {offset:.3f} | {min(ids)} | {max(ids)} | {len(r['paint'])} | {len(missed)} | {inside} |")
print("""
## Adaptive retry missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["ship338-new2.marked"]):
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

| Pass | Draw offers | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('draw-offer')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

The adaptive pair used the draw handoff four times. It recorded 17 late
callbacks versus 21 on the paired baseline. Sixteen ended within the
recurring band. Nine exceeded the threshold by first wake. At ID 323
the worker woke at 14.883 ms and finished signaling at 17.825 ms.
At ID 653 in pass two signaling completed at 8.294 ms but the UI
received the event at 17.693 ms after another wake merged.

The first adaptive output sample arrived about 200 ms after first paint.
Of 49 unseen IDs, 22 precede the first sample and 27 are inside the
sampled range. On retry the reader observed ID 1 through the last ID
with 11 gaps in the new build and 24 in the old one. All 11 missing
IDs reached paint. No physical scanout claim follows from sampling.

CPU load varied and reached 100 percent. These results do not isolate
a scheduling cause or demonstrate a stable improvement over the seven
delays in the earlier archive. Both 4K monitors returned to 60 Hz.

Replay with `python -X utf8 scripts/reminders-timing.py`.""")
