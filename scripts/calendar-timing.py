"""Audit 0.3.29 clock stages and correlate missing output markers with paint timing."""
from pathlib import Path
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))
prior = load("desktop-0.3.29")
print("""# Calendar release timing

## Previous adaptive callback delays

The limit is 12.5 ms. Times are relative to the preceding callback.
Wake is the first return from the compositor wait. Handoff is the first
event offer or message post. The difference between wake and handoff
includes device and visibility checks as well as scheduling.

| Pass | ID | Interval ms | Wake ms | Handoff ms | Remaining ms | Phase ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1, 2]:
    r = prior[f"ship329-new{i}.native"]
    for k, dt, phase in intervals(r):
        a, b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next(t for name, t in stages if name == "wake")
        handoff = next(t for name, t in stages if name in ("offer", "post"))
        assert 100 <= phase < 120
        late.append((wake, handoff))
        print(f"| {i} | {k} | {dt:.3f} | {wake:.3f} | {handoff:.3f} | {dt-handoff:.3f} | {phase:.3f} |")
assert len(late) == 13 and sum(w > 12.5 for w, _ in late) == 7
print(f"""
Seven callbacks had already missed the deadline on wake.
Another {sum(w <= 12.5 < h for w, h in late)} crossed it between wake and handoff.
The remaining {sum(h <= 12.5 for _, h in late)} crossed it after the first handoff attempt.
The peak of 17.621 ms included 15.354 ms before the first wake.
All thirteen ended in the same 20 ms band of a 593.75 ms period.

## Previous marked output pass

Every absent ID has a paint timestamp. The last column reports the first
later observed ID, so consecutive gaps can share a successor. Output gap
measures the time between the surrounding Desktop Duplication samples.
Phase is measured at paint. These are separate runs from the table above.

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates | Next ID |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship329-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert len(rows) == 26 and sum(n > 1 for *_, n in rows) == 18
for k, delay, later, gap, count in rows:
    after = next(i for q, n, i in r["output"] if i > k)
    print(f"| {k} | {paint[k]%5937500/10000:.3f} | {delay:.3f} | {later} | {gap} | {count} | {after} |")
print("""
Eighteen absent IDs had a successor with two accumulated updates.
The other eight had one. IDs 855 and 856 shared a gap. IDs 71, 570 and 926
were followed by another paint within 2.3 ms. ID 498 took 6.045 ms to
reach paint. These observations cannot establish physical scanout.

## Clock change

The compositor worker requests HighQoS after sustained short waits and
returns control to Windows after sustained slow or failed waits. The
request applies only to the dedicated clock thread. The code keeps the
native compositor wait, one pending callback and the same timing threshold.
It does not add synthetic callbacks or change system power settings.
""")

from statistics import median

runs = load("calendar-0.3.30")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.
The 60 Hz adaptive control recorded 719 intervals and zero late callbacks.
Queue recorded one late interval and event recorded zero.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.29 adaptive"), ("new", "0.3.30 adaptive"),
                    ("queue", "0.3.30 queue"), ("event", "0.3.30 event")]:
    pair = [runs[f"ship330-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"ship330-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship330-old1.native" if mode == "old" else "ship330-new1.native"]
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
    r = runs[f"ship330-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship330-new1.marked"]):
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

Five of the fifteen late adaptive callbacks were over budget on wake.
The other ten crossed the threshold after the first handoff attempt.
ID 485 in the first native pass fell inside the wide Island transition,
with 13.293 ms already elapsed before wake. All fifteen were in the same
scheduler band. Both adaptive builds had eight unseen markers in this
session. The older session had 26. The comparison cannot attribute that
difference to the new worker hint or prove that any marker reached scanout.
Both displays were verified at 3840 × 2160 and 60 Hz after testing.

Replay the archived measurements with `python -X utf8 scripts/calendar-timing.py`.""")
