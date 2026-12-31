"""Replay clock delivery and output observations from the Quick Controls release."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))
prior = load("calendar-0.3.30")
print("""# Quick Control Center timing

## Prior 120 Hz adaptive delays

Each stage is measured in milliseconds since the preceding callback.
Signal completion and event receipt can be concurrent. A missing stage
means the probe did not see it inside this interval. A merge indicates
another compositor tick arrived while one was still pending.

| Pass | ID | Interval | Wake | Signal complete | Event received | Merged | Phase |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1, 2]:
    r = prior[f"ship330-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = {}
        for q,name in r["events"]:
            if a < q <= b:
                stages.setdefault(name, (q-a)/10000)
        assert 100 <= phase < 120
        late.append(stages)
        sig = round(stages["signaled"],3) if "signaled" in stages else "—"
        print(f"| {i} | {k} | {dt:.3f} | {stages['wake']:.3f} | {sig} | {stages['event']:.3f} | {int('merged' in stages)} | {phase:.3f} |")
assert len(late) == 15 and sum(s["wake"]>12.5 for s in late) == 5
assert sum(s.get("signaled", 99)<=12.5 for s in late)==5
print("""
Five waits had exceeded the budget on wake. Four more crossed the limit
before signal completion. Five more had a completed signal by 12.5 ms but
the UI thread received it too late. For ID 904 there was no signal completion
inside the interval. IDs 841 and 1260 each merged another wake.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship330-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows] == [323,536,750,941,964,1107,1177,1249]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    assert (100<=phase<120)==(count==1)
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
Six of eight unseen IDs were painted within the 100–120 ms band in a
593.75 ms period. Five of those six were followed by another paint within
2.34 ms. The two outside the band had a successor with two accumulated
updates. ID 536 took 11.361 ms to reach paint. Desktop Duplication cannot
establish physical scanout or distinguish every dropped frame from a missed
capture. All eight IDs reached the application paint probe.

## Scheduling change

During interactive rendering the UI thread requests HighQoS if Windows
reports system-managed throttling. The existing motion guard releases the
hint at rest. The worker, delivery algorithm and 12.5 ms limit are unchanged.
""")



runs = load("controls-0.3.31")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue recorded zero late intervals and event recorded three.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.30 adaptive"), ("new", "0.3.31 adaptive"),
                    ("queue", "0.3.31 queue"), ("event", "0.3.31 event")]:
    pair = [runs[f"ship331-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship331-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship331-old1.native" if mode == "old" else "ship331-new1.native"]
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
    r = runs[f"ship331-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship331-new1.marked"]):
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
## Interpretation

The previous session recorded 15 late callbacks and eight unseen markers.
In this session the adaptive baseline had three late callbacks versus six
for the new build. The new peak was shorter and the separate marked pass
had three unseen IDs instead of seven. Variable load and the small sample
do not establish a causal improvement. IDs 501, 999 and 131 exceeded the
deadline by first wake. The other three crossed it after the first handoff.
Both default wide Island openings stayed below 12.5 ms over their first
twelve intervals. Both screens returned to 4K 60 Hz.

Replay the archived measurements with `python -X utf8 scripts/controls-timing.py`.""")
