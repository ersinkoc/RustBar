"""Audit the 24 prior callbacks and all 22 missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("world-0.3.36")["fast"]
print("""# Utilities timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship336-new{i}.native"]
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
assert len(late)==24
assert sum(100<=p<120 for _,p,_ in late)==21
assert sum(w>12.5 for _,_,w in late)==8
print("""
Of 24 delays, 21 ended in the 100–120 ms band of a 593.75 ms period.
Eight were over budget at first wake. In pass one at ID 145 the prior
draw returned at 1.722 ms and signaling finished at 12.032 ms. Another
wake at 17.845 ms merged before receipt at 24.535 ms. IDs 75 and 1425
also merged. In pass two at ID 583 the worker woke at 7.99 ms but
the previous draw returned at 17.95 ms. Queue delivery followed at
18.14 ms. A dash indicates a missing timestamp within that interval.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship336-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[112,154,169,253,255,304,324,386,449,479,520,608,707,751,771,822,894,965,970,1036,1108,1199]
assert [k for k,*_,n in rows if n==2]==[304,324,386,449,520,608]
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All 22 IDs reached paint. Six successors reported two accumulated
updates. Another paint followed ID 112 after 1.542 ms. IDs 751 and
1036 took more than 7 ms to reach paint. Output sampling cannot
establish physical scanout.

## Rejected scheduling experiment

After twelve fast frames the experimental UI requests high relative Playback
priority for the duration of the registration. Worker policy, clock
source and the 12.5 ms threshold are unchanged.
""")
archive = load("utilities-0.3.37")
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
assert len(runs) == 15
assert len({r["host"]["binary"] for r in runs.values()}) == 3
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

Each clock ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied. The final adaptive build ran separately after the experiment.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode, label in [("old", "0.3.36 adaptive"), ("new", "0.3.37 experiment adaptive"),
                    ("queue", "0.3.37 experiment queue"), ("event", "0.3.37 experiment event"),
                    ("final", "0.3.37 final adaptive")]:
    prefix = "final337" if mode == "final" else "ship337"
    if mode == "final":
        mode = "new"
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        ref = runs["ship337-old1.native" if mode == "old" else f"{prefix}-new1.native"]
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
    r = runs[f"final337-new{i}.native"]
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
for k, delay, later, gap, count in markers(runs["final337-new1.marked"]):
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

| Pass | Worker high priority | Merged | Fallback |
| --- | ---: | ---: | ---: |""")
for name,r in runs.items():
    stages = [stage for q,stage in r["events"]]
    print(f"| {name} | {stages.count('clock-high')} | {stages.count('merged')} | {stages.count('fallback')} |")
print("""
## Interpretation

The UI priority experiment was rejected. Its adaptive runs had 12 late
intervals versus eight on 0.3.36. The final build retains the 0.3.36
scheduling policy. The 60 Hz control used the experimental binary.

All seven final delays ended in the recurring band. Three were late
on first wake. In pass two at ID 787 the prior draw returned at 1.308 ms,
the signal completed at 11.021 ms and the UI received it at 18.913 ms,
after another wake merged. This locates the longest gap after signaling
without identifying the scheduling cause.

All seven missing final IDs reached paint. IDs 508 and 863 took over
8 ms to get there. Each successor reported one accumulated update.
The peak interval exceeded the paired baseline. Different CPU loads
and run order prevent attributing the lower counts to an improvement.
Both 4K monitors were verified at 60 Hz after testing.

Replay with `python -X utf8 scripts/utilities-timing.py`.""")
