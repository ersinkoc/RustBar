"""Replay 120 Hz delivery and compare the prior clock-phase hypothesis to busy probes."""
import csv
import gzip
import json
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs" / "benchmarks"
here = base / "phase-0.3.16"
old = [r for r in json.loads(gzip.decompress((base / "queue-0.3.15/runs.json.gz").read_bytes())) if r["run"] == 4]
runs = json.loads(gzip.decompress((here / "runs.json.gz").read_bytes()))
assert len({r["host"]["binary"] for r in old+runs if r["build"] == "0.3.15"}) == 1
for number in {r["run"] for r in runs}:
    pair = [r for r in runs if r["run"] == number]
    assert len(pair) == 2 and {r["mode"] for r in pair} == {"native", "marked"}
    assert len({r["host"]["binary"] for r in pair}) == 1

print("""# Interrupt timing and frame delivery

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
    if r["mode"] == "marked":
        paint = dict(reversed(r["paint"]))
        reader = [(stamp,i) for stamp,n,i in r["output"] if i]
        assert sorted(paint) == list(range(1,len(t)+1))
        assert reader and all(paint[i]<=stamp for stamp,i in reader)
        missing = sorted(paint.keys() - {i for _,i in reader})
        unseen = len(missing)
        if r in old:
            assert missing == [298]
        for i in missing:
            before = next((p for p in reversed(reader) if p[1]<i),None)
            after = next((p for p in reader if p[1]>i),None)
            gap = f"{(after[0]-before[0])/10000:.2f}" if before and after else "—"
            next_paint = f"{(paint[i+1]-paint[i])/10000:.2f}" if i+1 in paint else "—"
            out.append(f"| {label} | {i} | {phase(t[i-1][2]):.2f} | {(paint[i]-t[i-1][2])/10000:.2f} | {next_paint} | {gap} |")
    elif r in old:
        assert late == [184,540,896,968]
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

print("""
## Independent CPU probes

The probe starts one ordinary thread on every other available logical processor. Each polls a counter for 40 ms around the expected phase, then repeats half a period later. The recorded maximum gap includes preemption and interrupts. The threads do not call the compositor or sleep inside the sampling window. Affinity is confined to the short-lived probe process. Missed starts mean the thread woke after the entire sampling window. They remain in the archive and are excluded from the median.

| Capture | Window | Threads | Median largest gap ms | Missed starts | Rounds with a majority overlapping for at least 1 ms |
| --- | --- | ---: | ---: | ---: | ---: |""")
for path in sorted(here.glob("cores-*.csv")):
    with path.open(encoding="utf-8-sig") as f:
        rows = list(csv.DictReader(f))
    cpus = {r["cpu"] for r in rows}
    assert len(cpus)>=2 and len(rows)==len(cpus)*32
    for side in ["predicted","control"]:
        gaps = []
        aligned = 0
        for n in range(16):
            samples = [r for r in rows if r["window"]==side and int(r["round"])==n]
            assert {r["cpu"] for r in samples} == cpus
            spans = []
            for r in samples:
                gap,end = int(r["max_gap"]),int(r["end_of_gap"])
                if gap==0:
                    assert int(r["start"])==int(r["stop"]) and end==0
                    continue
                assert int(r["start"])<=end-gap<end<=int(r["stop"])
                spans.append((end-gap,end))
                gaps.append(gap/10000)
            aligned += any(sum(a<=p and p+10000<=b for a,b in spans)>len(cpus)//2 for p,_ in spans)
        print(f"| {path.stem} | {side} | {len(cpus)} | {median(gaps):.3f} | {16*len(cpus)-len(gaps)} | {aligned}/16 |")

timer = json.loads((here / "timer.json").read_text())
assert timer["frequency"] == 10_000_000 and timer["target_us"] == 2000
ticks = timer["ticks"]
durations = [((b-a)/10000, phase(b)) for a,b in zip(ticks,ticks[1:])]
assert min(dt for dt,p in durations) > 0
slow = [p for dt,p in durations if dt > 5]
print(f"""
With RustBar closed the independent 2 ms timer captured {len(ticks):,} completions. {sum(100<=p<120 for p in slow)} of {len(slow)} waits above 5 ms ended in the predicted phase. Its longest interval was {max(dt for dt,p in durations):.2f} ms. Both screens were at 60 Hz. The active probe sampled while the installed 0.3.15 instance was running. The closed probe repeated after it exited.

Run 1 uses the previous visual build. Run 2 shares the spring transition coefficients across the dock. Run 3 also limits update-region validation to paint events. The installed dock was open during runs 1 and 2, then closed for run 3. Host load and capture conditions differ. Counts are observations, not estimates of isolated code effects.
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
For 0.3.15, 184 started with a late clock wake. IDs 540, 896 and 968 also had dispatch delays. In the separate marked recording the clock woke 13.59 ms after callback 297. ID 298 reached paint and its successor followed 3.23 ms later. The reader saw 297 and 299. The trace cannot distinguish a superseded frame from an unobserved one.

The third run recorded late native callbacks 199, 483 and 1338. The first two waited 17.52 and 13.64 ms for clock wake. Callback 1338 took 6.78 ms from post to dispatch. The separate marked pass missed IDs 9, 73 and 1423. Only 1423 fell within the phase band.

Cross-processor pauses also occur without a RustBar render loop on those threads. The recordings do not identify a specific driver, prove physical scanout or justify excluding slow intervals. Run `python scripts/phase-report.py` to reproduce the tables.""")