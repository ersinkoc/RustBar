"""Reproduce the Windows 120 Hz comparison from anonymous tick and marker data."""
from pathlib import Path
from statistics import median
import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load", "intervals", "markers"))

prior = load("quota-0.3.25")
runs = load("insights-0.3.26")
assert len(runs) == 9
assert len({r["host"]["binary"] for r in runs.values()}) == 2
assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
print("""# Developer insights release timing

Two 12-second native runs per path in reverse order, followed by separate marked runs.
The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
The late threshold is strictly above 12.5 ms. The band counts intervals ending
100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

| Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for key, label in [("ship325-new", "Previous session 0.3.25"), ("ship326-old", "0.3.25 queue"),
                   ("ship326-new", "0.3.26 queue"), ("ship326-event", "0.3.26 event")]:
    source = prior if key.startswith("ship325") else runs
    pair = [source[f"{key}{i}.native"] for i in [1, 2]]
    marked = source[key + "1.marked"]
    for r in pair + [marked]:
        ref = prior["ship325-new1.native"] if "0.3.25" in label else runs["ship326-new1.native"]
        assert r["host"]["binary"] == ref["host"]["binary"]
        assert any(stage == "event" for _, stage in r["events"]) == ("event" in label)
    late = [row for r in pair for row in intervals(r)]
    peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
    band = sum(100 <= phase < 120 for _, _, phase in late)
    calls = sum(len(r["ticks"]) for r in pair)
    missing = list(markers(marked))
    print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
    if source is prior:
        assert len(late) == 9 and [r[0] for r in missing] == [481, 775, 844, 916, 987]

print("""
## Default queue intervals

First wake is relative to the preceding callback. Post cost spans the call to
PostMessage. Queue time ends when the UI retrieves that message. Dashes mean
a boundary is missing or concurrent. Merged counts a second tick observed while
the previous one was still pending. These spans can overlap scheduling delays.

| Session | Pass | ID | Interval ms | Phase ms | First wake ms | Post cost ms | Queue ms | Dispatch ms | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
for source, prefix in [(prior, "ship325"), (runs, "ship326")]:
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
for source, prefix in [(prior, "ship325"), (runs, "ship326")]:
    for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
        print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")

print("""
## The nine previous delays

IDs 1335, 39, 538, 823, 894 and 1108 spent over 4 ms posting the
clock message. IDs 765 and 836 spent 4.09 and 6.05 ms respectively
between retrieval and dispatch. For ID 195 the clock woke after 12.5 ms.
The new delivery path targets the retrieval-to-dispatch interval.
It cannot recover time spent waiting for the clock or posting a message.

All five previous unobserved IDs reached paint. IDs 481, 775 and 987
took over 6 ms to reach paint. Another paint followed 775 and 987 in
less than half a refresh period. For 844 and 916, the next paint was
more than 9 ms later. No successor reported multiple accumulated updates.
Neither stage proves delivery to a physical panel.

## Delivery audit

The new path dispatches validated ticks on the UI thread after resolving a
registered GPUI window. It retains the pending bit and does not synthesize
sample timestamps. The probe does not query repositories or services.
CPU percentages bracket each run. Counts refer to actual dispatch attempts.

| Run | CPU before / after | Direct | Dispatch | Merged |
| --- | ---: | ---: | ---: | ---: |""")
for k, r in runs.items():
    stages = [stage for _, stage in r["events"]]
    direct = stages.count("direct")
    assert (direct > 0) == ("-old" not in k)
    print(f"| {k} | {r['host']['before']} / {r['host']['after']} | {direct} | {stages.count('dispatch')} | {stages.count('merged')} |")
print("""
## Long intervals in this session

For the default queue, callback 523 in pass one took 28.209 ms. The signal
thread woke at 8.182 ms and spent 18.399 ms inside the posting interval.
The UI retrieved the message another 1.589 ms later. Dispatch then took
0.006 ms. Across all 17 default outliers the largest measured interval
between retrieval and dispatch was 0.030 ms. This leaves wake, posting
and queue delays unresolved. The older build recorded 26 late callbacks
in the same session and had fewer unobserved markers in its separate run.

On the optional event path, pass two callback 547 reached 67.297 ms.
Its first signal completed at 8.31 ms. Fallback started at 16.57 ms,
posting completed at 24.46 ms and retrieval occurred at 67.28 ms.
Five further ticks merged. Callback 482 in that pass also exceeded
25 ms, with the previous draw returning after 20.96 ms. These are elapsed
intervals. They do not identify which process or driver caused a delay.
The standard queue remains the default.
""")
print("\nReplay with `python -X utf8 scripts/insights-timing.py` from the repository root.")
