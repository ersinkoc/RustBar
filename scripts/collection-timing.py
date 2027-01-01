"""Audit the 22 prior callbacks and all 33 missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("markets-0.3.39")["fast"]
print("""# Daily collection timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"final339-new{i}.native"]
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
assert [k for k,_,_ in late]==[64,134,490,632,703,987,1201,1271,1342,1413,90,161,232,375,446,517,659,872,1014,1157,1228,1298]
assert all(100<=p<120 for _,p,_ in late)
assert sum(w>12.5 for _,_,w in late)==11
print("""
All 22 callbacks ended within the recurring 100–120 ms band of a
593.75 ms period. Eleven already exceeded the limit on first wake.
IDs 490, 872 and 1157 also had previous draw return times above
12.5 ms. At IDs 64, 517 and 1228 a second wake merged before event
receipt. The worker woke at 8.272 ms at ID 517 and the UI received
the signal at 16.886 ms. A dash means no completion stamp was
captured before the callback.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["final339-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[115,245,327,398,475,480,489,577,591,607,611,625,639,683,727,756,842,849,851,896,903,939,967,971,1090,1109,1146,1185,1198,1210,1251,1402,1405]
assert [k for k,*_,n in rows if n>1]==[475]
assert sum(100<=paint[k]%5937500/10000<120 for k,*_ in rows)==5
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All 33 IDs reached paint. Five paint stamps fell in the recurring
band. IDs 480, 896 and 1198 took over 6 ms to reach paint. The gap
around 1198 lasted 23.062 ms. Only the successor to 475 reported two
accumulated updates. These observations cannot prove physical scanout.

## Wide Island

The wide Live scene now finishes staging artwork before requesting
new DWM thumbnails. Controls remain available immediately. Clock source,
priorities and the late threshold are unchanged.
""")
archive = load("collection-0.3.40")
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
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode,label in [("old","0.3.39 adaptive"),("new","0.3.40 adaptive"),
                   ("queue","0.3.40 queue"),("event","0.3.40 event")]:
    prefix = "ship340"
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship340-old1.native" if mode == "old" else f"{prefix}-new1.native"]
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
    r = runs[f"ship340-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["ship340-new1.marked"]):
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

The first twelve wide Island intervals peaked at 8.383 and 8.390 ms
in the two native passes. The separate marked pass peaked at 14.024 ms
during opening. The paired 0.3.39 native peaks were 20.670 and 8.367 ms.
These short runs do not establish an overall improvement.

All twelve adaptive delays ended in the recurring band. Five were late
on first wake. In pass two at ID 1222 the worker woke at 10.079 ms and
finished signaling at 10.099 ms. Another wake merged before UI receipt
at 19.459 ms. At ID 794 signaling finished at 8.329 ms and receipt
followed at 15.463 ms.

The marked pass observed 1,422 of 1,437 IDs including both endpoints.
All fifteen unseen IDs reached paint. IDs 845 and 1128 were followed by
two accumulated updates. ID 481 reached paint after 6.739 ms. These
samples do not distinguish a skipped presentation from a missed capture.
The paired baseline had fewer late callbacks and fewer missing IDs.
The earlier archive had 22 delays and 33 missing IDs under different load.

Both monitors were restored to 4K 60 Hz. Replay this report with
`python -X utf8 scripts/collection-timing.py`.""")
