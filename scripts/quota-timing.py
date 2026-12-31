"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("ticker-0.3.24")
runs = load("quota-0.3.25")
assert len(runs) == 9
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Quota panel release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship324-new", "Previous session 0.3.24"), ("ship325-old", "0.3.24 queue"),
                   ("ship325-new", "0.3.25 queue"), ("ship325-event", "0.3.25 event")]:
    source = prior if key.startswith("ship324") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship324-new1.native"] if "0.3.24" in label else runs["ship325-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 10 and [r[0] for r in missing] == [76, 289, 480, 789, 931, 1145]

print("""
## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship324"), (runs, "ship325")]:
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
for source, prefix in [(prior, "ship324"), (runs, "ship325")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## Where the ten previous delays occurred

At IDs 289, 503, 1000 and 1427, the clock thread woke after the 12.5 ms
threshold. At IDs 579, 6, 76 and 360 the post took at least 3 ms. ID 787
spent 2.732 ms waiting in the queue. The first interval at ID 10 already
spent 12.016 ms waiting for a wake and merged another tick. All ten ended
in the same scheduling band. No single application change can be credited
with eliminating a system scheduling gap on this evidence.

All six missing IDs reached paint. IDs 76, 789 and 1145 had another paint
within half a refresh period. The first successor of ID 289 accumulated two
updates. ID 480 took 7.955 ms to reach paint. ID 931 had only 2.982 ms
between the captured neighbors. None of these facts proves physical scanout.

## Current release

Six of nine delays (1335, 39, 538, 823, 894 and 1108) spent more than
4 ms posting a message. IDs 765 and 836 spent more than 4 ms between
dequeue and dispatch. The first wake at 195 arrived after the threshold.
In the marked run three missing IDs reached paint more than 6 ms after
their callback. Each next captured sample reported one update. The early
path was exercised once across both native passes, so the difference
between versions cannot be attributed to it. The comparison used the
visual build before the local Claude cache fallback was added. All
provider readers were disabled during timing.

## Early delivery

A foreground task can start while the compositor is still posting a tick.
The single-window queue now rechecks the pending flag after an empty filtered
peek. It uses the same atomic claim as a queued dispatch. It does not create
extra ticks. The event option is unchanged. The visual probe uses synthetic
motion without polling provider accounts.
""")
for k, r in runs.items():
    if "-new" in k:
        count = sum(stage == "early" for _, stage in r["events"])
        print(f"- {k} recorded {count} early dispatch attempts.")
print("\nReplay with `python -X utf8 scripts/quota-timing.py` from the repository root.")
