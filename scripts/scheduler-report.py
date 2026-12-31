"""Replay the 0.3.17 matched timing runs and aggregate scheduler evidence."""
import csv
import gzip
import json
from pathlib import Path

base = Path(__file__).resolve().parents[1] / "docs" / "benchmarks"
here = base / "scheduler-0.3.17"
old = [r for r in json.loads(gzip.decompress((base / "phase-0.3.16/runs.json.gz").read_bytes())) if r["run"] == 3]
runs = json.loads(gzip.decompress((here / "runs.json.gz").read_bytes()))
assert len({r["host"]["binary"] for r in old+runs if r["build"] == "0.3.16"}) == 1
assert len(runs)==8 and {r["run"] for r in runs}=={1,2,3,4}
assert len({r["ticks"][0][2] for r in runs})==len(runs)
for number in {r["run"] for r in runs}:
    pair = [r for r in runs if r["run"] == number]
    assert len(pair) == 2 and {r["mode"] for r in pair} == {"native", "marked"}
    assert len({r["host"]["binary"] for r in pair}) == 1

print("""# Windows scheduling group transitions and 120 Hz frame delivery

The 0.3.15 audit identified a 100–120 ms band in a 593.75 ms period. This replay keeps that exact hypothesis and the 12.5 ms callback threshold. The 10 MHz performance counter is specific to these recordings. The phase origin depends on this Windows boot.

## Paired frame measurements

Each run covers 12 seconds on a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. CPU samples bracket the run. The separate marked pass reads a sequence marker using Desktop Duplication.

| Build | Mode | CPU % | Calls | p95 ms | Peak ms | Long | In band | Unseen |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
phase = lambda q: (q % 5937500) / 10000
details = []
out = []
for r in old + runs:
    t = r["ticks"]
    label = r["build"] + (" archive" if r in old else " · " + str(r["run"]))
    assert 11.9e9 < t[-1][1] < 12e9
    assert abs((t[-1][2]-t[0][2])*100 - t[-1][1]) < 1000000
    gaps = [(b[1]-a[1])/1e6 for a,b in zip(t,t[1:])]
    assert min(gaps) > 0
    late = [i for i,g in enumerate(gaps,2) if g>12.5]
    inside = sum(100 <= phase(t[i-1][2]) < 120 for i in late)
    unseen = "—"
    if r["run"]==2 and r not in old:
        assert any(stage=="handoff" for q,stage in r["events"])
    if r["run"]==3 and r not in old:
        assert any(stage=="priority-games" for q,stage in r["events"])
    if r["mode"] == "marked":
        paint = dict(reversed(r["paint"]))
        reader = [(stamp,i) for stamp,n,i in r["output"] if i]
        assert sorted(paint) == list(range(1,len(t)+1))
        assert reader and all(paint[i]<=stamp for stamp,i in reader)
        missing = sorted(paint.keys() - {i for _,i in reader})
        unseen = len(missing)
        if r in old:
            assert missing == [9, 73, 1423]
        for i in missing:
            before = next((p for p in reversed(reader) if p[1]<i),None)
            after = next((p for p in reader if p[1]>i),None)
            gap = f"{(after[0]-before[0])/10000:.2f}" if before and after else "—"
            next_paint = f"{(paint[i+1]-paint[i])/10000:.2f}" if i+1 in paint else "—"
            out.append(f"| {label} | {i} | {phase(t[i-1][2]):.2f} | {(paint[i]-t[i-1][2])/10000:.2f} | {next_paint} | {gap} |")
    elif r in old:
        assert late == [199, 483, 1338]
    for i in late:
        a,b = t[i-2][2],t[i-1][2]
        events = {key:q for q,key in r["events"] if a<q<=b}
        events.update(previous=a,call=b)
        def delta(start,end):
            x,y = events.get(start),events.get(end)
            return f"{(y-x)/10000:.2f}" if x and y and x<=y else "—"
        details.append(f"| {label} | {r['mode']} | {i} | {phase(b):.2f} | {gaps[i-2]:.2f} | {delta('previous','wake')} | {delta('post','dispatch')} | {delta('dispatch','call')} |")
    cpu = r["host"]
    print(f"| {label} | {r['mode']} | {cpu['before']}/{cpu['after']} | {len(t)} | {sorted(gaps)[(len(gaps)*95-1)//100]:.2f} | {max(gaps):.2f} | {len(late)} | {inside} | {unseen} |")

with (here / "scheduler.csv").open() as source:
    counters = list(csv.DictReader(source))
assert [int(r["period"]) for r in counters] == list(range(1,22))
assert all(int(r["processors"]) == 32 for r in counters)
def total(field):
    return sum(int(r[field]) for r in counters)
assert total("matching_chain") == total("transition_samples") == 1014
print(f"""
## Kernel sampling

A separate local Windows Performance Recorder session sampled CPU call stacks and recorded clock interrupts, ISR and DPC events. The trace reported zero lost events. Kernel sample locations were matched to public symbols for the installed Windows kernel. Only counts per complete period are included. No raw ETL, stack addresses or process identifiers are distributed.

All {total('matching_chain'):,} samples at `KiTransitionSchedulingGroupGeneration` followed this call chain, from caller to callee.

`KiQuantumEnd → KiGroupSchedulingQuantumEnd → KiGroupSchedulingGenerationEnd → KiTransitionSchedulingGroupGeneration`

All 32 logical processors appeared in each of the 21 complete periods. {total('idle_path')} samples included the idle loop. {total('phase_95_120')} fell between 95 and 120 ms, a wider descriptive range than the original 100–120 ms callback band. These are sample counts, not invocation counts. The immediate trigger is the scheduler's end-of-generation path at quantum end. No particular application, driver or scheduling policy was established as its upstream cause.

The control executable is the 0.3.16 visual build. Trial 2 used direct clock dispatch. Trial 3 requested the Windows Games multimedia scheduling profile during animation. Neither trial improved the count of late callbacks and both were reverted. Trial 4 keeps the original Windows dispatch and priority. A separate motion clock limits the extra spring travel after an isolated late frame and repays the deferred time on the next step. It never schedules synthetic callbacks or changes the measurements. The maximum deferral is half the median period of the last seven accepted intervals.
""")
print("""
## Long intervals

Milliseconds. A dash means no ordered pair in the interval. Each row uses the last matching event.

| Build | Mode | ID | Phase | Interval | Previous to wake | Post to dispatch | Dispatch to call |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(details))
print("""
## Unobserved IDs

| Build | ID | Phase ms | Call to paint ms | Next paint ms | Reader gap ms |
| --- | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(out))
print("""
For the archived 0.3.16 run the first two late callbacks were dominated by clock wake and the third waited 6.78 ms for UI dispatch. In its marked run the next output samples after 9 and 73 each had two accumulated desktop updates. For 1423 the next paint followed after just 1.41 ms. All reached paint. A reader gap is insufficient to determine whether a specific frame reached physical scanout.

The final run recorded late callbacks 635 and 1205. Both were in the original phase band. The marked run had four unobserved IDs, including 480 outside that band. The 0.3.16 repeat observed every output marker despite four late callbacks in the independent native run. These outcomes measure different stages.

Neither the native nor the marked runs control machine load. The observations are not a guarantee of zero stalls. See the [previous independent CPU controls](PHASE.md) and [DXGI frame information](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/ns-dxgi1_2-dxgi_outdupl_frame_info). Replay with `python scripts/scheduler-report.py` from the repository root.""")
