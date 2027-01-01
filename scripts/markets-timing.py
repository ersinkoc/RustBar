"""Audit the 17 prior callbacks and all 11 missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("reminders-0.3.38")["fast"]
print("""# Markets timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship338-new{i}.native"]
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
assert [k for k,_,_ in late]==[38,252,323,536,679,750,821,1390,195,266,409,653,693,764,835,978,1121]
assert sum(100<=p<120 for _,p,_ in late)==16
assert sum(w>12.5 for _,_,w in late)==9
print("""
Sixteen of 17 delays ended within the recurring 100–120 ms band of
a 593.75 ms period. Nine already exceeded the limit on first wake.
At ID 323 signaling ended at 17.825 ms after a 14.883 ms wake.
At ID 653 the signal completed at 8.294 ms but the UI received it at
17.693 ms after a second wake merged. At ID 1121 the previous draw
itself took over 14 ms to return.

## Prior marked retry

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship338-new2.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[236,307,379,481,521,592,664,1091,1162,1305,1438]
assert [k for k,*_,n in rows if n>1]==[592]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All 11 IDs reached paint. IDs 481 and 521 took 6.498 and 7.960 ms
respectively. The output gap around 481 was 21.056 ms. Only the
successor to 592 reported two accumulated updates. The first and last
markers were present. None of this establishes physical scanout.

## Rejected bounded offer check

In the experimental build only, after a fast event the UI may check for an already published offer once
around 11 ms after delivery. A timeout without an offer returns to the
ordinary wait. No synthetic ticks or threshold changes are involved.
""")
archive = load("markets-0.3.39")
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
assert len(runs) == 18
assert len({r["host"]["binary"] for r in runs.values()}) == 3
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for prefix,mode,label in [
    ("ship339","old","0.3.38 control"),
    ("ship339","new","0.3.39 experiment adaptive"),
    ("ship339","queue","0.3.39 experiment queue"),
    ("ship339","event","0.3.39 experiment event"),
    ("final339","old","0.3.38 paired control"),
    ("final339","new","0.3.39 final adaptive"),
]:
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship339-old1.native" if mode == "old" else f"{prefix}-new1.native"]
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
    r = runs[f"final339-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Final adaptive missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["final339-new1.marked"]):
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

| Pass | Recovered offers | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('offer-recovered')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

The bounded check never claimed a pending offer on timeout. Both
adaptive builds recorded 30 late callbacks during that experiment.
The check was removed. The final build retains 0.3.38 scheduling.

All 22 final delays ended in the recurring band. At ID 64 the worker
woke at 14.381 ms, completed signaling at 14.427 ms and the UI received
the event at 20.786 ms. At ID 517 in pass two the signal completed at
8.282 ms but receipt took until 16.886 ms. Both late compositor wakes
and delays after signaling remain visible.

The marked pass observed 1,404 distinct IDs out of 1,437 including both
endpoints. All 33 unseen IDs reached paint. A single successor reported
multiple updates. The paired baseline missed 38 IDs. Variable CPU load
and the higher peak on the final candidate prevent a claim of a stable
improvement. The 17 late callbacks and 11 unseen IDs in the previous
archive remain a better result than this run.

Both 4K monitors returned to 60 Hz. Replay with
`python -X utf8 scripts/markets-timing.py`.""")
