"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("designs-0.3.27")
runs = load("forms-0.3.28")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Dock shapes and first wide Island opening

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship327-new", "Previous session 0.3.27 adaptive"), ("ship328-old", "0.3.27 adaptive"),
                   ("ship328-new", "0.3.28 adaptive"), ("ship328-queue", "0.3.28 queue"), ("ship328-event", "0.3.28 event")]:
    source = prior if key.startswith("ship327") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship327-new1.native"] if "0.3.27" in label else runs["ship328-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label or "adaptive" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 10 and len(missing) == 23

print("""
## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship327"), (runs, "ship328")]:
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
for source, prefix in [(prior, "ship327"), (runs, "ship328")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## Review of 0.3.27

Eight of ten earlier long intervals ended in the original scheduler band.
The two others both followed the first request for a wide Island, at
callback 482. All 23 unobserved IDs reached paint. Five had a successor
with multiple accumulated updates. Paint cannot establish physical scanout.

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
All eight passes exercise the same transition. The numbers are elapsed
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
The new layout stages native window thumbnails across successive compositor
callbacks and uses smaller textures for landscape tiles. The initial request
still renders the Island, navigation, titles and controls. The benchmark
includes the subsequent frames. The table below checks whether the work
has simply moved later into the transition.

| Build and pass | Peak over first 12 intervals (ms) | Late intervals |
| --- | ---: | ---: |""")
for series, prefix in ((prior, "ship327-new"), (runs, "ship328-old"), (runs, "ship328-new")):
    for n in (1, 2):
        ticks = series[f"{prefix}{n}.native"]["ticks"]
        start = next(i for i, t in enumerate(ticks) if t[0] == 1)
        gaps = [(b[1]-a[1])/1e6 for a, b in zip(ticks[start:start+12], ticks[start+1:start+13])]
        assert len(gaps) == 12
        print(f"| {prefix} / {n} | {max(gaps):.3f} | {sum(g>12.5 for g in gaps)} |")
print("""
Both adaptive opening intervals in the new build stayed under 9 ms. None of
the first twelve intervals crossed 12.5 ms in either pass. The first wide
Island still has a missing marker (480) in the separate capture. All eleven
remaining long intervals in the two native passes ended in the previously
identified scheduler band. Peak latency was 19.468 ms. These trials cannot
prove zero stalls or delivery of every frame.
""")
print("\nReplay with `python -X utf8 scripts/forms-timing.py` from the repository root.")
