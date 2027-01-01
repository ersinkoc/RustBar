"""Audit the 12 prior callbacks and all 15 missing output markers."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
prior = load("collection-0.3.40")["fast"]
print("""# Smart performance timing

## Prior 120 Hz adaptive delays

All times are milliseconds from the previous callback. The limit is 12.5 ms.
Delivery starts at signal completion or the return from PostMessage.
Wait and drawing can overlap. A worker wake is the first clock return.

| Pass | ID | Interval | Phase | Wake | Signal or post complete | UI receipt | Previous draw return |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
late = []
for i in [1,2]:
    r = prior[f"ship340-new{i}.native"]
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
assert [k for k,_,_ in late]==[105,248,320,82,153,224,509,794,1008,1079,1222,1435]
assert all(100<=p<120 for _,p,_ in late)
assert sum(w>12.5 for _,_,w in late)==5
print("""
All twelve intervals ended in the 100–120 ms band of a 593.75 ms
period. Five were late on first wake. In pass one at ID 248 the
worker woke at 8.806 ms and finished signaling at 14.138 ms.
In pass two at ID 794 signaling completed at 8.329 ms but receipt
followed at 15.463 ms. At ID 1222 another wake merged before receipt
at 19.459 ms. A dash indicates a missing stamp within the interval.

## Prior marked pass

| ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| --- | ---: | ---: | ---: | ---: | ---: |""")
r = prior["ship340-new1.marked"]
paint = dict(r["paint"])
rows = list(markers(r))
assert [k for k,*_ in rows]==[133,205,333,347,419,481,490,561,632,703,774,845,1128,1200,1413]
assert [k for k,*_,n in rows if n>1]==[845,1128]
assert sum(100<=paint[k]%5937500/10000<120 for k,*_ in rows)==10
for k,delay,later,gap,count in rows:
    phase = paint[k]%5937500/10000
    print(f"| {k} | {phase:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All fifteen IDs reached paint. Ten were painted in the recurring band. A second paint followed ID 419
within 0.983 ms. ID 481 took 6.739 ms to reach paint. The gap
around ID 845 was 23.279 ms. The successors to IDs 845 and 1128
each reported two accumulated updates. Physical scanout remains
unproven.

## Active versus idle

The active benchmark uses a visible dock, scripted lens motion and
Island transitions. The active profile disables idle reduction because
the scripted lens does not produce physical input. The separate idle
test leaves that policy on. No synthetic
frames are counted and the 12.5 ms threshold is unchanged.
""")
archive = load("smart-0.3.41")
wake = archive["wake_us"]
assert len(wake)==8 and min(wake)>=0
assert all(f"{m} passed {c} coverage" in archive["fixture"] for m in ["dock","taskbar"] for c in ["partial","primary","secondary","span"])
print("""## First build private desktop checks

A test-only selector substitutes the fixture HWND for the foreground
handle on a non-input desktop. The Windows visibility checks, client
coordinates, monitor bounds and RustBar windows are real. Lock, unlock
and tray messages target the test window only. No user lock occurs.
The wake test forces the idle flag then calls the dock input handler.
Times end at render entry, excluding physical input and scanout.

| Wake | Milliseconds |
| --- | ---: |""")
for i,us in enumerate(wake,1):
    print(f"| {i} | {us/1000:.3f} |")
print(f"\nMedian {median(wake)/1000:.3f} ms.\n")
for item in archive["fixture"]:
    print(f"- {item}")
print()
final_wake=archive["final_wake_us"]
assert len(final_wake)==8 and min(final_wake)>=0
print("## Follow-up wake checks")
print("\nThe shared artwork build passed the same coverage, tray and simulated lock checks.")
print("Wake to render entry in microseconds was " + ", ".join(map(str,final_wake)) + ".")
print(f"Median {median(final_wake)/1000:.3f} ms.\n")
controls = archive["controls"]
assert set(controls) == {"adaptive","event","queue"}
print("""## First build private desktop control

The 60 Hz runs use a 25 ms limit. They do not exercise high refresh scheduling.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |""")
for mode, row in controls.items():
    assert row["hz"]==60
    print(f"| {mode} | {row['intervals']} | {row['late']} | {row['peak_ns']/1e6:.3f} | {row['p95_ns']/1e6:.3f} |")
runs = archive["fast"]
assert len(runs) == 24
assert len({r["host"]["binary"] for r in runs.values()}) == 4
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""
## 4K 120 Hz comparison

The first build ran three modes. The second pair used adaptive delivery
after sharing Island artwork and skipping unchanged task strip redraws.
The third pair compared two worker profiles with identical UI code.
Each mode ran twice for 12 seconds in reverse order, then once with
output markers. Native and marked passes run separately. CPU load varied.

| Version and mode | Callbacks | Late | In band | Peak ms | Unseen | Multiple updates after gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for prefix,mode,label in [
    ("ship341","old","0.3.40 first control"),
    ("ship341","new","0.3.41 first adaptive"),
    ("ship341","queue","0.3.41 first queue"),
    ("ship341","event","0.3.41 first event"),
    ("final341","old","0.3.40 paired control"),
    ("final341","new","0.3.41 shared artwork"),
    ("clock341","old","0.3.41 shared artwork repeat"),
    ("clock341","new","0.3.41 Games worker"),
]:
    pair = [runs[f"{prefix}-{mode}{i}.native"] for i in [1, 2]]
    marked = runs[f"{prefix}-{mode}1.marked"]
    for r in pair + [marked]:
        control = "final341-new1.native" if prefix=="clock341" else "ship341-old1.native"
        ref = runs[control if mode == "old" else f"{prefix}-new1.native"]
        if prefix == "clock341" and mode=="new":
            assert any(n=="games" for _,n in r["events"])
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
## Shared artwork callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"final341-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Shared artwork missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["final341-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
## Games worker callback delays

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for i in [1, 2]:
    r = runs[f"clock341-new{i}.native"]
    for k, dt, phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name, (q-a)/10000) for q, name in r["events"] if a < q <= b]
        wake = next((t for name, t in stages if name == "wake"), float("nan"))
        handoff = next((t for name, t in stages if name in ("offer", "post")), float("nan"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake:.3f} | {handoff:.3f} |")
print("""
## Games worker missing markers

| ID | Callback to paint ms | Next paint ms | Output gap ms | Updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k, delay, later, gap, count in markers(runs["clock341-new1.marked"]):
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

The first launch did not meet the placement check and was excluded
before acquisition. The placement wait now allows six seconds. The
measurement interval and monitor checks are unchanged.

The shipping build shares four scene textures across tiles and full
pages. The first prototype held eight. Unchanged secondary strips skip
redraw requests. The shipped code also avoids requesting a second routine
redraw while a motion frame is pending.

The shipping binary recorded 22 delays over 2,874 callbacks in one
series and eight over 2,878 in the repeat. The marked passes missed
7 of 1,440 IDs and 10 of 1,438 respectively. All 30 delays ended in
the recurring band. At ID 296 in the first series the worker woke at
12.656 ms and the UI received the signal at 18.402 ms after another
wake. IDs 865 and 935 had draw returns above 13 ms. On the first
marked pass ID 739 took 9.436 ms to reach paint. The next paint
followed 2.442 ms later.

The Games scheduling experiment reduced the peak to 16.797 ms but had
14 late intervals versus eight on the same UI with Playback. Both
marked passes missed ten IDs. The Games change was removed. The release
retains Playback. Load varied and neither comparison establishes a
repeatable overall improvement or proves physical display of every frame.

Both displays were verified at 3840 × 2160 and 60 Hz after testing.
Replay with `python -X utf8 scripts/smart-timing.py`.""")
