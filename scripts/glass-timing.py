"""Audit callback, signal and paint timing on separate native and marked traces."""
from pathlib import Path
from statistics import median
import runpy
import re

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))


def audit(runs, prefix):
    late = []
    print("""
| Pass | ID | Interval ms | Phase ms | Prior draw return | First wake | Signal complete | UI receipt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
    for i in [1,2]:
        run = runs[f"{prefix}{i}.native"]
        for k,dt,phase in intervals(run):
            a,b = [t[2] for t in run["ticks"][k-2:k]]
            stages = [(name,(q-a)/10000) for q,name in run["events"] if a < q <= b]
            def first(*names, since=0):
                return next((t for name,t in stages if name in names and t>=since),None)
            wake = first("wake")
            end = first("signaled","posted",since=wake or 0)
            receipt = first("event","dequeue")
            late.append((k,phase,wake))
            cells = [first("returned"),wake,end,receipt]
            times = " | ".join("—" if t is None else f"{t:.3f}" for t in cells)
            print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {times} |")
    print("""
| Unseen ID | Paint phase ms | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: | ---: |""")
    marked = runs[prefix+"1.marked"]
    paint = dict(marked["paint"])
    missing = list(markers(marked))
    for k,delay,later,gap,count in missing:
        print(f"| {k} | {paint[k]%5937500/10000:.3f} | {delay:.3f} | {later} | {gap} | {count} |")
    return late,missing,paint


print("""# Glass optics timing

The native callback limit is strictly above 12.5 ms. Stage times are relative
to the previous callback. A dash means no matching event before that callback
interval ended. Signaling can return after the UI has already consumed a tick.
Marked output is sampled in a separate run. Phase is measured modulo 593.75 ms.

## 0.3.43 release control""")
late,missing,paint = audit(load("materials-0.3.43"),"release343-new")
assert [k for k,_,_ in late]==[276,277,489,916,1058,1129,1271,1413,889]
assert [k for k,_,w in late if w>12.5]==[489,916,1058]
assert all(100<=p<120 for _,p,_ in late)
assert [k for k,*_ in missing]==[35,107,320,393,748,890,961,1033,1104]
assert all(100<=paint[k]%5937500/10000<120 for k,*_ in missing)
assert [k for k,*_,n in missing if n>1]==[890]
print("""
Three first wakes exceeded the limit. The UI received IDs 1129 and 1413
after another worker wake. ID 889 was still finishing the previous draw
at 12.526 ms. All nine late callbacks and all nine unseen paint timestamps
landed in the 100–120 ms phase band. Timing alone cannot identify the cause.

Every unseen ID reached paint. IDs 748 and 1033 had another paint within
two milliseconds. ID 890 had an 18.543 ms output gap and the only successor
with multiple accumulated updates. These samples cannot prove physical scanout.

## 0.3.44

The foreground pump checks for a ready event between runnables. It leaves
delivery to the existing pump and reuses a single queue receiver per batch.
No replacement timestamps or synthetic ticks are inserted. This targets
contention after wake and cannot repair a late compositor wake itself.

Replay with `python -X utf8 scripts/glass-timing.py`.""")

print("""
## Isolated 60 Hz Island meter

Each mode used a disposable desktop profile. All meters stopped sampling
at completion. These runs do not establish 120 Hz behavior.

| Mode | Intervals | Late | Peak ms | P95 ms |
| --- | ---: | ---: | ---: | ---: |""")
meter = Path(__file__).resolve().parents[1] / "docs/benchmarks/glass-0.3.44/meter.txt"
rows = re.findall(r"(\w+) clock\nMeter intervals=(\d+) late=(\d+) peak_ns=(\d+) p95_ns=(\d+) hz=60\nCompleted meter stopped sampling",meter.read_text(encoding="utf-8"))
assert [r[0] for r in rows] == ["adaptive","queue","event"]
for mode,count,late,peak,p95 in rows:
    assert int(peak)>=int(p95)>0 and int(count)>int(late)
    print(f"| {mode} | {count} | {late} | {int(peak)/1e6:.3f} | {int(p95)/1e6:.3f} |")

print("""
## Paired 4K 120 Hz comparison

Windows detected both monitors. Only DISPLAY1 changed to 120 Hz. Both
returned to 3840 × 2160 at 60 Hz. Native runs used ABBA order starting
with 0.3.44. The two marked passes ran separately. The tests used the
default dock and Island and did not measure the cost of glass rendering.

| Version | Late / intervals | Peak ms | In band | Unseen / painted | CPU before / after by pass |
| --- | ---: | ---: | ---: | ---: | --- |""")
runs = load("glass-0.3.44")
assert len(runs) == 6 and len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
for key,version in [("old","0.3.43"),("new","0.3.44")]:
    a,b,m = [runs["release344-"+key+s] for s in ("1.native","2.native","1.marked")]
    assert a["host"]["binary"] == b["host"]["binary"] == m["host"]["binary"]
    delays = list(intervals(a)) + list(intervals(b))
    total = len(a["ticks"]) + len(b["ticks"]) - 2
    peak = max(dt for _,dt,_ in delays)
    band = sum(100 <= p < 120 for _,_,p in delays)
    cpu = ", ".join(f"{r['host']['before']} / {r['host']['after']}" for r in (a,b))
    print(f"| {version} | {len(delays)} / {total} | {peak:.3f} | {band} | {len(list(markers(m)))} / {len(m['paint'])} | {cpu} |")
print("""
The new build had more late callbacks and unseen IDs. At ID 436 the
worker woke at 8.248 ms, completed the post at 13.225 ms and merged
four more ticks before the UI dequeued the message at 49.753 ms. The
older build showed a similar sequence at ID 52. Neither trace identifies
what blocked the UI. No batch-yield events were recorded. This run does
not demonstrate a benefit from the pump change. VIS-13 remains open.

### 0.3.44 callback and marker details""")
assert not any(stage=="batch-yield" for r in runs.values() for _,stage in r["events"])
delays, missing, _ = audit(runs,"release344-new")
assert len(delays)==27 and len(missing)==19
