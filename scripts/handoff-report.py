"""Replay the 0.3.19 callback handoff and 0.3.20 crossover."""
from pathlib import Path
import gzip
import json
from statistics import median

root = Path(__file__).resolve().parents[1]
data = json.loads(gzip.decompress((root / "docs/benchmarks/handoff-0.3.20/runs.json.gz").read_bytes()))
runs = data["runs"]
assert len(runs) == 27
assert len({r["ticks"][0][2] for r in runs.values()}) == len(runs)
old = runs["release319-new1.native"]["host"]["binary"]
new = runs["release320-new1.native"]["host"]["binary"]
confirmed = runs["confirm320-new1.native"]["host"]["binary"]
assert len({old,new,confirmed})==3

print("""# 4K callback handoff and output markers

The same 3840 × 2160 secondary ran at 120 Hz for each capture. The primary stayed at 60 Hz. Both screens were restored to 60 Hz. Each pass covers 12 seconds. The late threshold is strictly above 12.5 ms. Band counts use the [previously identified](SCHEDULER.md) 100–120 ms range within the 593.75 ms period on this boot. The counter runs at 10 MHz. CPU readings bracket each pass. They do not control competing workloads.

## Native callbacks and independent marked passes

Archive refers to the previous release. Placement used only the old executable. Default and limited compare normal scheduling against a temporary restriction of the entire disposable test process to logical processors 21, 30 and 31. First compares normal scheduling on both versions. Final repeats the comparison with the notification history fix included in 0.3.20. Repeat reverses the order on the exact same final binaries after the 292.99 ms stall. The first four passes in each comparison reverse the order. The two marked passes use Desktop Duplication.

| Series | Version | Mode | CPU % | Calls | p95 ms | Peak ms | Late | In band | Unseen |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
delays = []
markers = []
for name, r in runs.items():
    host = r["host"]
    assert host["binary"] == (confirmed if name.startswith(("confirm320-new","repeat320-new")) else new if name.startswith("release320-new") else old)
    assert 8 < median(r["blanks"]) < 9
    series = "Archive" if name.startswith("release319") else "First" if name.startswith("release320") else "Repeat" if name.startswith("repeat320") else "Final"
    if name.startswith("probe320"):
        series = "Limited" if "-new" in name else "Default"
    ver = "0.3.20" if host["binary"] != old else "0.3.19"
    mode = name.split(".")[-1]
    t = r["ticks"]
    assert 11.9e9 < t[-1][1] < 12e9
    gaps = [(b[1]-a[1])/1e6 for a,b in zip(t,t[1:])]
    assert min(gaps)>0
    late = [i for i,g in enumerate(gaps,2) if g>12.5]
    inside = sum(100<=t[i-1][2]%5937500/10000<120 for i in late)
    unseen = "—"
    if mode == "marked":
        paint = dict(reversed(r["paint"]))
        reader = [(q,n,k) for q,n,k in r["output"] if k]
        assert sorted(paint)==list(range(1,len(t)+1))
        assert reader and all(paint[k]<=q for q,n,k in reader)
        missing = sorted(paint.keys()-{k for q,n,k in reader})
        unseen = len(missing)
        if series=="Archive":
            assert missing == [443,481,723]
        if series=="Archive" or (series=="Final" and ver=="0.3.20"):
            for i in missing:
                prev = next((q for q,n,k in reversed(reader) if k<i),None)
                after = next(((q,n) for q,n,k in reader if k>i),None)
                pair = lambda a,b: "—" if a is None or b is None else f"{(b-a)/10000:.3f}"
                markers.append(f"| {ver} | {i} | {pair(t[i-1][2],paint[i])} | {pair(paint[i],paint.get(i+1))} | {pair(paint[i],prev)} | {pair(prev,after[0] if after else None)} | {after[1] if after else '—'} |")
    elif series=="Archive" or (series=="Final" and ver=="0.3.20"):
        for i in late:
            first, last = t[i-2][2],t[i-1][2]
            stages = [(q,s) for q,s in r["events"] if first<q<=last]
            def stamp(key,limit):
                return max((q for q,s in stages if q<=limit and s==key),default=None) if limit else None
            dequeue=stamp("dequeue",last) or stamp("promoted",last)
            returned=stamp("returned",last)
            post=stamp("post",dequeue)
            wake=stamp("wake",post)
            def ms(a,b):
                return "—" if a is None or b is None else f"{(b-a)/10000:.3f}"
            delays.append(f"| {ver} | {name.split('.')[0][-1]} | {i} | {gaps[i-2]:.4f} | {ms(first,returned)} | {ms(first,wake)} | {ms(wake,post)} | {ms(post,dequeue)} | {ms(dequeue,last)} |")
    print(f"| {series} | {ver} | {mode} | {host['before']}/{host['after']} | {len(t)} | {sorted(gaps)[int(.95*len(gaps))]:.2f} | {max(gaps):.2f} | {len(late)} | {inside} | {unseen} |")

print("""
## Late intervals in the original and final builds

All columns after ID are milliseconds. Prior return and wake are both relative to the preceding callback and overlap. Retrieval includes promoted clock messages. Wake measures time since the previous callback, including the normal wait for the next tick. The post timestamp precedes PostMessageW. The queue interval includes posting and the time until message retrieval. It cannot distinguish an unavailable UI thread from time spent in the OS. A dash means no ordered pair was available within this interval.

| Version | Pass | ID | Interval | Prior draw returned | To wake | Wake to post | Post attempt to dequeue | Dequeue to callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(delays))
print("""
All nine preceding draw requests returned within 2.10 ms, before the next post. Three of the original nine intervals woke at approximately 8.3 ms but took another 4–6 ms to dequeue. In the other six the wait to wake exceeded 10 ms. In all nine the signal was posted within 0.03 ms of wake. The common phase matches a scheduler transition measured separately. No trace here identifies an exclusive upstream trigger.

The second final 0.3.20 pass started at 100% CPU load. Its largest interval was 292.99 ms. The previous request returned after 1.202 ms, wake occurred after 7.882 ms and the post attempt after 7.891 ms. The UI retrieved the message at 292.843 ms. There was no second wake in the interval. This isolates a 284.953 ms gap but cannot distinguish a blocking post, a long system stall and descheduling without a concurrent OS trace. The other interval above 30 ms lasted 36.75 ms and had three merged ticks before retrieval.

## Missing output markers

Times are in milliseconds. Previous output offset is the timestamp of the last output sample with an earlier ID minus the missing ID's paint time. A positive offset means the earlier ID was still sampled after the paint. Accumulated is the desktop update count for the first observed successor.

| Version | ID | Callback to paint | Next paint | Previous output offset | Output gap | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
""".rstrip())
print("\n".join(markers))
print("""
All three original IDs reached paint. The next paints followed after 2.20, 4.66 and 3.81 ms. ID 480 appeared twice before 482. The missing ID 481 was the first Live Island expansion in the original run. In the first 0.3.20 comparison the expansion occurred at ID 480, which was observed. The next ID 481 was still absent. IDs 166, 174 and 307 in that run were followed by samples with two accumulated updates. Each observed successor reports one update. No measurement here establishes whether the missing images reached physical scanout.

## Independent processor comparison

The [counter probe](../scripts/clock-control.cpp) ran on alternating sets of logical processors in even, odd, odd, even order. The odd probe changed only the starting index. Each row summarizes 32 predicted windows. Gaps include interrupts and preemption. Empty windows are counted separately.

| Logical processor | Median maximum gap ms | p90 maximum gap ms | Missed windows |
| ---: | ---: | ---: | ---: |""")
assert len(data["cpu"]) == 4
for i in range(32):
    windows = [row for rows in data["cpu"] for row in rows if row[0]==i and row[2]=="predicted"]
    assert len(windows)==32
    d = sorted(r[5]/10000 for r in windows if r[5])
    print(f"| {i} | {median(d):.3f} | {d[int(.9*len(d))]:.3f} | {32-len(d)} |")
print("""
Limiting placement to three processors with low observed gaps increased late intervals from 22 to 29 across the two native passes. The shipping build preserves Windows placement. In the first comparison, 0.3.19 had 19 late callbacks and 0.3.20 had 12. The first marked comparison had 4 unobserved IDs on 0.3.19 and 11 on 0.3.20. In the final and repeat native passes together, 0.3.20 logged 54 late intervals in 5,706 callbacks versus 31 in 5,753 for 0.3.19. The 292.99 ms stall did not recur in the repeat, which peaked at 21.83 ms on 0.3.20. Host load varied. The final comparison indicates a regression risk and the cause remains open. Replay with `python -X utf8 scripts/handoff-report.py` from the repository root.""")
