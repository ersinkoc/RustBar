"""Replay paired callback and Desktop Duplication captures with no desktop images."""
import gzip
import json
from pathlib import Path

base = Path(__file__).resolve().parents[1] / "docs/benchmarks"
old = json.loads(gzip.decompress((base / "pipeline-0.3.12/readback.json.gz").read_bytes()))
runs = json.loads(gzip.decompress((base / "delivery-0.3.13/runs.json.gz").read_bytes()))
assert len(runs) == 6
for n in (1, 2, 3):
    pair = [r for r in runs if r["run"] == n]
    assert {r["mode"] for r in pair} == {"native", "marked"}
    assert len({r["host"]["binary"] for r in pair}) == 1

print("""# 4K delivery at 120 Hz

Each 12-second run covers the dock, Island expansion and page changes. Native runs measure callbacks. Marked runs add a reader that can miss short-lived frames. Neither test measures light emitted by the display. Counts use a strict 12.5 ms threshold.

| Build | Run | Mode | Host CPU % before/after | Calls | p95 ms | Max ms | Long | Unseen IDs |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
details = []
for r in old + runs:
    t = r["ticks"]
    gaps = [(b[1] - a[1]) / 1e6 for a, b in zip(t, t[1:])]
    assert min(gaps) > 0 and 11.9e9 < t[-1][1] < 12e9
    rate = (t[-1][2] - t[0][2]) * 1e6 / t[-1][1]
    late = [i for i, dt in enumerate(gaps, 2) if dt > 12.5]
    missing = []
    marked = r["mode"] == "marked"
    if marked:
        paints = {i: q for i, q in reversed(r["paint"])}
        seen = {i for q, _, i in r["output"] if i}
        assert set(paints) == set(range(1, len(t)+1)) and seen and seen <= paints.keys()
        missing = sorted(paints.keys() - seen)
    if r in old and marked:
        for i in [601, 722, 843]:
            q = t[i-1][2]
            extra = [(a-q)/rate for a, stage in r["events"] if stage == "request" and q < a < q + rate*7]
            assert len(extra) == 1 and 5 < extra[0] < 7
    if r in old:
        assert (missing if marked else late) == ([481, 601, 604, 722, 843] if marked else [109, 481])
    label = f"{r['build']} | {r['run']} | {r['mode']}"
    tail = sorted(gaps)[(len(gaps)*95-1)//100]
    print(f"| {label} | {r['host']['before']}/{r['host']['after']} | {len(t)} | {tail:.2f} | {max(gaps):.2f} | {len(late)} | {len(missing) if marked else '—'} |")
    for i in missing if marked else late:
        q = t[i-1][2]
        events = [(stamp, key) for stamp, key in r["events"] if t[i-2][2] < stamp <= q]
        post = next((stamp for stamp, key in reversed(events) if key == "post"), None)
        dispatch = next((stamp for stamp, key in reversed(events) if key == "dispatch"), None)
        delay = f"{(dispatch-post)/rate:.2f}" if post and dispatch and dispatch >= post else "—"
        paint = f"{(paints[i]-q)/rate:.2f}" if marked else "—"
        details.append(f"| {label} | {i} | {t[i-1][1]/1e9:.3f} | {gaps[i-2]:.2f} | {delay} | {paint} |")
print("""
## Late native callbacks and missing output markers

| Build | Run | Mode | ID | Time s | Prior interval ms | Post to dispatch ms | Call to paint ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(details))
print("""
In 0.3.12, callback 109 followed a long UI dispatch and 481 coincided with the first expansion. Marker 481 also fell at expansion. After markers 601, 722 and 843, a second paint request arrived about 6 ms later without another compositor dispatch. Marker 604 spent most of a refresh interval reaching paint. Missing IDs cannot distinguish coalesced presentation from a late reader.

In 0.3.13, Island region changes rely on the scheduled draw and avoid a redundant Windows repaint. Clip and resize events are recorded independently. Run 1 measures the scheduling change alone. Run 2 includes the transparent window changes. Run 3 raises the priority of the compositor signal worker and covers sustained dock animation in the UI scheduling guard. These sequential runs have different background loads. The archived results establish observations under those conditions only.

Reproduce with `python scripts/delivery-report.py` from the repository root.""")
