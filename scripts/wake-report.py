"""Replay the clock wake, local thread and marker evidence, without ETL files."""
import gzip
import json
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs" / "benchmarks"
def load(folder):
    return json.loads(gzip.decompress((base / folder / "runs.json.gz").read_bytes()))

capture = load("wake-0.3.21")
prior = load("handoff-0.3.20")["runs"]
runs = capture["runs"]

def intervals(r):
    ticks = r["ticks"]
    assert 11.9e9 < ticks[-1][1] < 12e9
    gaps = [(b[1]-a[1])/1e6 for a,b in zip(ticks,ticks[1:])]
    assert min(gaps)>0
    return gaps

def unseen(r):
    paints = dict(reversed(r["paint"]))
    assert sorted(paints)==list(range(1,len(r["ticks"])+1))
    seen = [(q,n,k) for q,n,k in r["output"] if k]
    assert seen and all(paints[k]<=q for q,n,k in seen)
    return paints, seen, sorted(paints.keys()-{k for q,n,k in seen})

print("""# Frame wake and scheduling evidence

All native runs last 12 seconds on a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. Both screens were verified at 60 Hz after testing. The late threshold remains 12.5 ms. Band counts use the [previously identified](SCHEDULER.md) 100–120 ms range in a 593.75 ms period on this boot. The performance counter runs at 10 MHz.

## Where the old stall occurred

The [earlier report](HANDOFF.md) measured 292.99 ms at callback 546. The previous draw returned at +1.202 ms, wake occurred at +7.882 ms and posting began at +7.891 ms. The UI retrieved the message at +292.843 ms. That trace has no return timestamp for the post and no simultaneous kernel trace. It cannot separate a blocked call from descheduling. No second wake was recorded before retrieval.
""")
old = prior["confirm320-new2.native"]
assert round(intervals(old)[544],2)==292.99
a,b = [t[2] for t in old["ticks"][544:546]]
assert [s for q,s in old["events"] if a<q<b].count("wake")==1

print("""## Concurrent Windows trace

An instrumented build using the original message queue recorded timestamps before and after PostMessageW. A simultaneous Windows Performance Recorder trace captured context switches and ready events. The trace reported zero lost events. Only events for the UI and clock threads were retained here, with their identifiers replaced by role numbers. No raw ETL or unrelated process names are included. The [CSwitch](https://learn.microsoft.com/en-us/windows/win32/etw/cswitch) and [ReadyThread](https://learn.microsoft.com/en-us/windows/win32/etw/readythread) timestamps are compared on the same counter.

Each row covers one late interval. Wake is measured from the preceding callback. Post span includes time spent off CPU while inside the post. Ready waits show the longest ready-to-run pair completely inside the interval. These times overlap. A dash means no complete pair was seen. All durations are in milliseconds.

| ID | Interval | To first wake | Post span | UI ready wait | Clock ready wait |
| ---: | ---: | ---: | ---: | ---: | ---: |""")
trace = capture["trace"]
def ready_wait(lo,hi,thread):
    ready = None
    samples = []
    for q,j,k in trace["switches"]:
        if lo<q<=hi and thread==j:
            if k=="ready":
                ready=q
            elif k=="in":
                if ready is not None:
                    samples.append((q-ready)/10000)
                ready=None
    return f"{max(samples):.3f}" if samples else "—"
for i,g in enumerate(intervals(trace),2):
    if g<=12.5:
        continue
    lo,hi = [t[2] for t in trace["ticks"][i-2:i]]
    ev = [(q,k) for q,k in trace["events"] if lo<q<=hi]
    wake = next(q for q,k in ev if k=="wake")
    post = next(q for q,k in ev if k=="post")
    ret = next((q for q,k in ev if k=="posted" and q>=post),None)
    span = f"{(ret-post)/10000:.3f}" if ret else "—"
    print(f"| {i} | {g:.3f} | {(wake-lo)/10000:.3f} | {span} | {ready_wait(lo,hi,1)} | {ready_wait(lo,hi,2)} |")

print("""
Several mechanisms are visible. At ID 586 the UI was ready but did not run for about 6.88 ms. At ID 1153 the clock thread waited about 6.04 ms after becoming ready. Neither observation establishes what happened in the untraced 292.99 ms interval.

## Direct wake trial and final comparison

The trial compares the instrumented queued path with an auto-reset event. The UI offers the event only while waiting for one window. The clock thread can signal the UI without posting to its message queue. If unclaimed at the following tick, the final implementation routes the pending request back to the queue. Multiple windows and nested loops retain message delivery. No thread priorities or CPU masks are changed by the new path.

The trial recorded a 99.09 ms interval with ten merged ticks. Final and Reverse compare the event path with the old release. The candidate recorded 33 long intervals versus 31 and remains optional. Ship compares the standard shipping path against 0.3.20, followed by two explicit --event-clock checks using the same binary. The candidate comparison uses the 0.3.20 visual binary and the new build including fallback. CPU readings bracket each run. Event and fallback counts are restricted to the timed window, excluding warm-up. Marked runs use Desktop Duplication separately. The table counts late callbacks and missing output IDs independently.

| Series | Path | Mode | CPU % | Calls | p95 ms | Peak ms | Late | In band | Events | Fallbacks | Unseen |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
assert len(runs)==26 and len({r["ticks"][0][2] for r in runs.values()})==26
assert len({r["host"]["binary"] for r in runs.values()})==5
for name,r in runs.items():
    t = r["ticks"]
    assert 8<median(r["blanks"])<9
    h = r["host"]
    g = intervals(r)
    trial = name.startswith("event")
    new = "-new" in name
    series = "Trial" if trial else "Reverse" if name.startswith("reverse") else "Final"
    path = ("Event" if new else "Queue") if trial else ("0.3.21" if new else "0.3.20")
    if path=="0.3.20" and "-old" in name:
        assert h["binary"]==old["host"]["binary"]
    if name.startswith("ship321"):
        series = "Ship"
        new = "-event" in name
        if new:
            path = "0.3.21 event"
            assert h["binary"]==runs["ship321-new1.native"]["host"]["binary"]
    mode = name.split(".")[-1]
    measured = [s for q,s in r["events"] if t[0][2]<q<=t[-1][2]]
    events = measured.count("event")
    assert bool(events)==new
    late = [i for i,d in enumerate(g,1) if d>12.5]
    inside = sum(100<=t[i][2]%5937500/10000<120 for i in late)
    missing = len(unseen(r)[2]) if mode=="marked" else "—"
    print(f"| {series} | {path} | {mode} | {h['before']}/{h['after']} | {len(t)} | {sorted(g)[int(len(g)*.95)]:.2f} | {max(g):.2f} | {len(late)} | {inside} | {events} | {measured.count('fallback')} | {missing} |")

print("""
## Paired event candidate results

Both orders use the same visual builds. CPU load was uncontrolled, and each set of four timing runs covers 48 seconds per build. The marked runs use a separate output reader. The absence of the earlier extreme interval in a small sample cannot establish that it has been eliminated.

| Version | Native calls | Late | In band | Peak ms | Marked IDs | Unseen |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for build,v in [("old","0.3.20"),("new","0.3.21")]:
    rs=[runs[f"{s}321-{build}{i}.native"] for s in ("final","reverse") for i in [1,2]]
    ids=[runs[f"{s}321-{build}1.marked"] for s in ("final","reverse")]
    assert len({r["host"]["binary"] for r in rs+ids})==1
    late=[(g,t[2]) for r in rs for g,t in zip(intervals(r),r["ticks"][1:]) if g>12.5]
    print(f"| {v} | {sum(len(r['ticks']) for r in rs)} | {len(late)} | {sum(100<=q%5937500/10000<120 for g,q in late)} | {max(g for g,q in late):.2f} | {sum(len(r['ticks']) for r in ids)} | {sum(len(unseen(r)[2]) for r in ids)} |")
print("""
## Release defaults

These are the two default timing passes per release, excluding marked and experimental passes. Background load varies. Seeing a lower peak in a short comparison cannot establish that the 292.99 ms stall is fixed.
""")
for build,v in [("old","0.3.20"),("new","0.3.21")]:
    rs=[runs[f"ship321-{build}{i}.native"] for i in [1,2]]
    marked=runs[f"ship321-{build}1.marked"]
    assert len({r["host"]["binary"] for r in rs+[marked]})==1
    gaps=[g for r in rs for g in intervals(r)]
    print(f"- {v} recorded {sum(g>12.5 for g in gaps)} late intervals in {sum(len(r['ticks']) for r in rs)} calls. Peak {max(gaps):.2f} ms. Separate marked pass missed {len(unseen(marked)[2])} of {len(marked['ticks'])} IDs.")
print("""
## All 40 unobserved markers from 0.3.20

Each ID reached the paint probe. Paint delay starts at the callback. Next paint measures the time until the next ID was painted. Output gap spans the last observed earlier ID and first observed later ID. The accumulated count belongs to that later sample. An accumulated count above one can indicate merged desktop updates. No reader sample proves physical scanout.

| Run | ID | Phase ms | Paint delay ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
band=short=multiple=0
for name,count in [("confirm320",25),("repeat320",15)]:
    r=prior[name+"-new1.marked"]
    p,s,ids=unseen(r)
    assert len(ids)==count
    for i in ids:
        q=r["ticks"][i-1][2]
        before=next(t for t,n,k in reversed(s) if k<i)
        after,n,_=next(row for row in s if row[2]>i)
        phase=q%5937500/10000
        dt=(p[i+1]-p[i])/10000
        band+=100<=phase<120
        short+=dt<1000/240
        multiple+=n>1
        print(f"| {name} | {i} | {phase:.3f} | {(p[i]-q)/10000:.3f} | {dt:.3f} | {(after-before)/10000:.3f} | {n} |")
print(f"""
Of 40 IDs, {band} landed in the scheduler band, {short} were followed by another paint in less than half a refresh interval and {multiple} had a successor with multiple accumulated desktop updates. These categories overlap. The original stall and output misses came from separate runs. Replay with `python -X utf8 scripts/wake-report.py` from the repository root.""")
