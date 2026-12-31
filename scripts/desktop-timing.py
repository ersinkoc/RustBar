"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("forms-0.3.28")
runs = load("desktop-0.3.29")
assert len(runs) == 12
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Desktop tools and compositor handoff

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship328-new", "Previous session 0.3.28 adaptive"), ("ship329-old", "0.3.28 adaptive"),
                   ("ship329-new", "0.3.29 adaptive"), ("ship329-queue", "0.3.29 queue"), ("ship329-event", "0.3.29 event")]:
    source = prior if key.startswith("ship328") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship328-new1.native"] if "0.3.28" in label else runs["ship329-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label or "adaptive" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 11 and [k for k, *_ in missing] == [480, 513, 643, 645, 857, 928, 1141, 1368, 1427]

print("""
## Default delivery intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Signal to receipt ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship328"), (runs, "ship329")]:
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
            print(f"| {prefix} | {i} | {k} | {dt:.3f} | {phase:.3f} | {wake} | {delta('signaled', 'event')} | {cost} | {queued} | {delta('dequeue', 'dispatch')} | {int('merged' in first)} |")

print("""
## Markers absent from Desktop Duplication

Every listed ID reached the paint probe. The output gap spans the nearest observed
IDs on either side. Accumulated updates refer to the first later observation.
No probe here establishes physical scanout or distinguishes every compositor drop
from a missed capture.

| Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship328"), (runs, "ship329")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## Review of the previous release

All eleven late intervals ended in the previously observed 100–120 ms
scheduler band. In pass two, IDs 893, 1107 and 1320 crossed the limit
before the clock worker woke. In pass one, signal completion preceded UI
receipt by more than 4 ms at 340, 411 and 910. These are elapsed times,
including scheduling. The 19.468 ms peak at 1178 transferred a signal to
the queue after a second compositor wake. The new implementation gives
a waiting consumer one more tick to claim a delivered event. A busy
consumer still uses the normal fallback. No sample is rescheduled.

The nine earlier missing markers all reached paint. The first wide Island
request was ID 480, with 6.555 ms between callback and paint. The surrounding
output samples were 20.217 ms apart. ID 928 had a successor paint in
2.453 ms. Every first successor observation reported one accumulated
update. This does not distinguish a missed capture from a missed presentation.

## Handoff counts including warm-up

| Run | CPU before / after | Event | Post | Fallback | Retained | Merged |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for k, r in runs.items():
    stages = [stage for _, stage in r["events"]]
    print(f"| {k} | {r['host']['before']} / {r['host']['after']} | {stages.count('event')} | {stages.count('post')} | {stages.count('fallback')} | {stages.count('retained')} | {stages.count('merged')} |")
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
        return next(((q-a)/10000 for q, s in r["events"] if a < q <= b and s == stage), float("nan"))
    print(f"| {name} | {idx+2} | {(b-a)/10000:.3f} | {offset('returned'):.3f} | {offset('wake'):.3f} |")
print("""
The new layout stages native window thumbnails across successive compositor
callbacks and uses smaller textures for landscape tiles. The initial request
still renders the Island, navigation, titles and controls. The benchmark
includes the subsequent frames. The table below checks whether the work
has simply moved later into the transition.

| Build and pass | Peak over first 12 intervals (ms) | Late intervals |
| --- | ---: | ---: |""")
for series, prefix in ((prior, "ship328-new"), (runs, "ship329-old"), (runs, "ship329-new")):
    for n in (1, 2):
        ticks = series[f"{prefix}{n}.native"]["ticks"]
        start = next(i for i, t in enumerate(ticks) if t[0] == 1)
        gaps = [(b[1]-a[1])/1e6 for a, b in zip(ticks[start:start+12], ticks[start+1:start+13])]
        assert len(gaps) == 12
        print(f"| {prefix} / {n} | {max(gaps):.3f} | {sum(g>12.5 for g in gaps)} |")
print("""
## Current results

In the two adaptive runs the worker woke after 12.5 ms in seven of the
thirteen long intervals. All thirteen ended in the original scheduler band.
The new grace period did not trigger during either adaptive run. The lower
late count in this session cannot be attributed to that change.

The adaptive marked pass had more unseen IDs than the queue-only pass.
An accumulated count above one can mean several changes arrived between
reads. It does not show that a particular frame was ever visible.
""")
for prefix in ("new", "queue", "event"):
    rows = list(markers(runs[f"ship329-{prefix}1.marked"]))
    accumulated = sum(n != "—" and n > 1 for _,_,_,_,n in rows)
    print(f"- {prefix} had {len(rows)} unseen IDs, of which {accumulated} had a successor with multiple updates.")
print("\nReplay with `python -X utf8 scripts/desktop-timing.py` from the repository root.")
