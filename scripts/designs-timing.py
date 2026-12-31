"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("insights-0.3.26")
runs = load("designs-0.3.27")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Adaptive clock and 120 Hz delivery

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship326-new", "Previous session 0.3.26"), ("ship327-old", "0.3.26 queue"),
                   ("ship327-new", "0.3.27 adaptive"), ("ship327-queue", "0.3.27 queue"), ("ship327-event", "0.3.27 event")]:
    source = prior if key.startswith("ship326") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship326-new1.native"] if "0.3.26" in label else runs["ship327-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label or "adaptive" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 17 and [r[0] for r in missing] == [18,20,25,27,60,168,317,479,494,501,523,664,666,806,923,986,1163,1198,1376]

print("""
## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship326"), (runs, "ship327")]:
    for i in (1, 2):
        for k, dt, phase in intervals(source[f"{prefix}-new{i}.native"]):
            r = source[f"{prefix}-new{i}.native"]
            a, b = [v[2] for v in r["ticks"][k-2:k]]
            first = {}
            for q, stage in r["events"]:
                if a < q <= b:
                    first.setdefault(stage, (q-a)/10000)
            def delta(start, end):
                if start not in first or end not in first or first[end] < first[start]:
                    return "—"
                return f"{first[end]-first[start]:.3f}"
            wake = round(first["wake"], 3) if "wake" in first else "—"
            cost, queued = delta("post", "posted"), delta("posted", "dequeue")
            print(f"| {prefix} | {i} | {k} | {dt:.3f} | {phase:.3f} | {wake} | {cost} | {queued} | {delta('dequeue', 'dispatch')} | {int('merged' in first)} |")

print("""
## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship326"), (runs, "ship327")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## Review of 0.3.26

Fifteen of the seventeen earlier late arrivals ended in the 100–120 ms
scheduler band. In pass one, posting callback 523 took 18.399 ms. Two
separate delays outside the band (482 and 481) spent 6.934 and 9.110 ms
in the Windows queue. Dispatch after retrieval took at most 0.030 ms
in the 17 cases. The new path uses the event only while the UI advertises
an active wait. Busy UI threads and additional windows use queued delivery.
The previous version and the forced queue control use normal queue delivery.

All nineteen missing IDs reached paint. A second paint followed 168,
923, 1163, 1198 and 1376 in less than half a refresh. IDs 479 and 1198
took over 6 ms to reach paint. The successor samples all reported one
accumulated update. These categories overlap. This is insufficient to
separate compositor loss from missed observations.

## Handoff counts including warm-up

| Run | CPU before / after | Event | Post | Fallback | Merged |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for k, r in runs.items():
    stages = [stage for _, stage in r["events"]]
    print(f"| {k} | {r['host']['before']} / {r['host']['after']} | {stages.count('event')} | {stages.count('post')} | {stages.count('fallback')} | {stages.count('merged')} |")
print("""
## First wide Island transition

For every native pass, locate the first callback that requests the wide Live
panel after four seconds of dock motion. Measure the next callback interval,
the preceding draw return and first clock wake relative to that request.
This transition is reproduced in all eight passes. The numbers are elapsed
times, so they cannot isolate a Windows or GPU root cause.

| Pass | Next ID | Interval ms | Draw returned ms | Wake ms |
| --- | ---: | ---: | ---: | ---: |""")
for name, r in runs.items():
    if not name.endswith(".native"):
        continue
    idx = next(i for i, t in enumerate(r["ticks"]) if t[0] == 1)
    a, b = [v[2] for v in r["ticks"][idx:idx+2]]
    def offset(stage):
        return next((q-a)/10000 for q, s in r["events"] if a < q <= b and s == stage)
    print(f"| {name} | {idx+2} | {(b-a)/10000:.3f} | {offset('returned'):.3f} | {offset('wake'):.3f} |")
print("""
The adaptive path had ten intervals above the threshold. Eight ended in the
original scheduling band. The two outside the band occurred at the first
wide Island transition in both runs. The clock woke near 8.3 ms and the
previous draw returned after 11.4 ms in each case. The adaptive path had
the lowest native peak and late count, and the most unseen output IDs in
the separate marked comparison. Five of its 23 unseen IDs had a successor
observation with multiple accumulated updates. Different CPU loads preclude
attributing all changes to the handoff.
""")
print("\nReplay with `python -X utf8 scripts/designs-timing.py` from the repository root.")
