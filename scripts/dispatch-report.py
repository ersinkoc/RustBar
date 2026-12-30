"""Replay paired timing and desktop output traces without any monitor changes."""
import gzip
import json
from pathlib import Path


def load(name):
    path = Path(__file__).resolve().parents[1] / "docs/benchmarks" / name
    return json.loads(gzip.decompress((path / "runs.json.gz").read_bytes()))


prior = [r for r in load("delivery-0.3.13") if r["run"] == 3]
pair = load("dispatch-0.3.14")
assert len(pair) == 8
for build in (1, 2, 3, 4):
    group = [r for r in pair if r["run"] == build]
    assert {r["mode"] for r in group} == {"native", "marked"}
    assert len({r["host"]["binary"] for r in group}) == 1
assert {r["host"]["binary"] for r in prior + pair if r["build"] == "0.3.13"} == {prior[0]["host"]["binary"]}

print("""# Frame delivery and queue timing

The comparison uses a 3840 × 2160 secondary display at 120 Hz. The primary stayed at 60 Hz. Each run covers four seconds each of dock motion, expansion and page changes. Native runs measure callbacks. Marked runs add a Desktop Duplication reader and sequence numbers. CPU values are endpoint samples for the whole machine.

| Build | Mode | CPU % start/end | Calls | p95 ms | Peak ms | Over 12.5 ms | Unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |""")
native = []
markers = []
for number, run in enumerate(prior + pair):
    old = number < len(prior)
    label = run["build"] + (" archive" if old else " repeat" if run["build"] == "0.3.13" else " initial" if run["run"] == 2 else " priority" if run["run"] == 3 else " surface")
    t = run["ticks"]
    assert t[0][1] == 0 and 11.9e9 < t[-1][1] < 12e9
    rate = (t[-1][2] - t[0][2]) * 1e6 / t[-1][1]
    gaps = [(b[1] - a[1]) / 1e6 for a, b in zip(t, t[1:])]
    assert min(gaps) > 0
    late = [i for i, dt in enumerate(gaps, 2) if dt > 12.5]
    missing = "—"
    if not old and run["run"] == 4:
        transitions = [stage for q, stage in run["events"] if t[0][2] <= q <= t[-1][2] and stage in ("clip", "resize")]
        assert transitions == ["clip"] * 8, transitions
    if run["mode"] == "native":
        if old:
            assert late == [42, 301, 482, 800, 1014, 1258, 1369]
        for i in late:
            q = t[i-1][2]
            events = [(stamp, key) for stamp, key in run["events"] if t[i-2][2] < stamp <= q]
            def last(key):
                return next((a for a, b in reversed(events) if b == key), None)

            def span(a, b):
                return f"{(b-a)/rate:.2f}" if a and b and b >= a else "—"

            native.append(f"| {label} | {i} | {gaps[i-2]:.2f} | {span(t[i-2][2],last('wake'))} | {span(last('wake'),last('post'))} | {span(last('post'),last('dispatch'))} |")
    else:
        paint = dict(reversed(run["paint"]))
        seen = [(q, n, i) for q, n, i in run["output"] if i]
        assert sorted(paint) == list(range(1, len(t)+1))
        assert seen and all(paint[i] <= q for q, n, i in seen)
        ids = sorted(paint.keys() - {i for q, n, i in seen})
        if old:
            assert ids == [283, 481, 483, 639, 782, 1067, 1138, 1374]
        missing = len(ids)
        for i in ids:
            before = next((row for row in reversed(seen) if row[2] < i), None)
            after = next((row for row in seen if row[2] > i), None)
            delta = f"{(paint[i+1]-paint[i])/rate:.2f}" if i+1 in paint else "—"
            interval = f"{(after[0]-before[0])/rate:.2f}" if before and after else "—"
            neighbours = f"{before[2] if before else '—'} / {after[2] if after else '—'}"
            markers.append(f"| {label} | {i} | {(paint[i]-t[i-1][2])/rate:.2f} | {delta} | {neighbours} | {interval} |")
    cpu = run["host"]
    p95 = sorted(gaps)[(len(gaps)*95-1)//100]
    print(f"| {label} | {run['mode']} | {cpu['before']}/{cpu['after']} | {len(t)} | {p95:.2f} | {max(gaps):.2f} | {len(late)} | {missing} |")

print("""
## Late callbacks

Times are in milliseconds. Each row uses the last matching event within that interval. A dash means no ordered pair was recorded.

| Build | ID | Gap | Previous callback to wake | Wake to post | Post to dispatch |
| --- | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(native))
print("""
## Unseen markers

| Build | ID | Call to paint ms | Next paint ms | Adjacent IDs | Reader interval ms |
| --- | ---: | ---: | ---: | --- | ---: |""")
print("\n".join(markers))
print("""
All eight archived IDs reached paint. Five had a successor within 5 ms. ID 481 coincided with the first expansion and a 28 ms gap between adjacent observations. IDs 639 and 1138 also had adjacent output IDs with no matching sample. These records cannot distinguish a superseded frame from an unobserved one or establish physical scanout.

The final native run recorded two long intervals. Dispatch followed posting by 7.65 ms for ID 188 and 3.44 ms for ID 1328. In the separate marked run, 509 reached paint and its successor followed 3.02 ms later. Both runs show exactly eight region changes and zero window resizes during measurement. CPU load differed across runs, so these numbers do not establish a general zero-stall guarantee.

Version 0.3.14 selects Island size before requesting placement, checks DWM cloaking less often for visible windows and services a pending compositor message between short foreground batches. The priority build replaced the multimedia scheduling registration with a scoped thread priority change during motion. The surface build retains that change and reserves a clipped backing surface so opening the Island only changes the native region. The control and candidates ran sequentially under changing machine load. The comparison cannot isolate the effect of any single change.

Replay with `python scripts/dispatch-report.py` from the repository root.""")
