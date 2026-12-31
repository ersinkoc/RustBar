"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("shelf-0.3.23")
runs = load("ticker-0.3.24")
assert len(runs) == 9
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Dock ticker release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship323-new", "Previous session 0.3.23"), ("ship324-old", "0.3.23 queue"),
                   ("ship324-new", "0.3.24 queue"), ("ship324-event", "0.3.24 event")]:
    source = prior if key.startswith("ship323") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship323-new1.native"] if "0.3.23" in label else runs["ship324-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 8 and [r[0] for r in missing] == [288, 481, 502, 1072]

print("""
## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship323"), (runs, "ship324")]:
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
            print(f"| {prefix} | {i} | {k} | {dt:.3f} | {phase:.3f} | {wake} | {cost} | {queued} | {int('merged' in first)} |")

print("""
## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship323"), (runs, "ship324")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## Findings from the previous release

The first clock wake arrived more than 12.5 ms after the preceding callback for
IDs 919 and 34. Posting took at least 2 ms for 279, 334 and 350. Queue retrieval
took at least 2 ms for 334, 1132 and 1416. ID 1132 merged a second tick. For 990
the first wake at 10.07 ms left less than 2.5 ms for delivery. These observations
describe delays at multiple stages and do not identify a single driver.

All four earlier missing markers reached paint. A successor followed IDs 288,
502 and 1072 in less than half of one 120 Hz period. ID 481 reached paint
after 5.746 ms and the next paint followed in 5.385 ms. Each successor sample
reported one update. No earlier ID can be certified as physically displayed.

The optional event path can now claim a signaled frame before one queued
foreground batch. The standard path remains the default. The probe animates
the dock without access to personal notifications. Reproduce the tables with
`python -X utf8 scripts/ticker-timing.py` from the repository root.""")
