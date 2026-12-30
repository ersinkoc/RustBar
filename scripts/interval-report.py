"""Audit callback, GPUI paint and Desktop Duplication coverage without inferring scanout."""
from pathlib import Path
import csv
import json
import math
from statistics import median

root = Path(__file__).resolve().parents[1] / "docs/benchmarks"
scenes = ("Dock", "Expansion", "Pages")


def read(folder, name):
    with (folder / f"{name}.csv").open(encoding="utf-8-sig") as file:
        return [{k: int(v) for k, v in row.items()} for row in csv.DictReader(file)]


def analyze(version, trial=False):
    folder = root / ("output-" + version)
    if trial:
        folder = folder / "standby"
        version += " trial"
    native, marked, updates = (read(folder, name) for name in ("native", "marked", "output"))
    for label, rows in (("Native", native), ("Marked", marked)):
        blanks = json.loads((folder / f"{label.lower()}.json").read_text(encoding="utf-8-sig"))
        assert len(blanks) == 120 and 8 < median(blanks) < 9
        assert rows[0]["callback_ns"] == 0 and 11_900_000_000 < rows[-1]["callback_ns"] < 12_000_000_000
        gaps = sorted((b["callback_ns"] - a["callback_ns"]) / 1e6 for a, b in zip(rows, rows[1:]))
        assert gaps[0] > 0
        print(f"| {version} | {label} | {len(rows)} | {len(rows)/12:.2f} | {median(gaps):.3f} | "
              f"{gaps[math.ceil(.95*len(gaps))-1]:.3f} | {max(gaps):.3f} | {sum(g>12.5 for g in gaps)} |")
    seen = {u["id"] for u in updates if u["id"]}
    assert seen and min(seen) >= 1 and max(seen) <= len(marked)
    assert all(a["qpc"] <= b["qpc"] for a, b in zip(updates, updates[1:]))
    return native, marked, updates, seen


print("""# 120 Hz interval audit · 0.3.10

Each run follows the compositor for 12 seconds on a 3840 × 2160 secondary display.
The native run has no output reader. The marked run draws a sequence number
and reads it back through Desktop Duplication. The two runs cannot be aligned
by frame ID. Neither timing series proves optical display delivery.

| Version | Run | Callbacks | Per second | Median ms | p95 ms | Max ms | Over 12.5 ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
old, previous, samples, observed = analyze("0.3.9")
trial_native, trial_ticks, trial_updates, trial_seen = analyze("0.3.10", True)
native, marked, updates, seen = analyze("0.3.10")
paints = read(root / "output-0.3.10", "paint")
painted = {p["id"] for p in paints}
assert all(1 <= p["id"] <= len(marked) and p["qpc"] >= marked[p["id"]-1]["qpc"] for p in paints)
assert seen <= painted
print("""
## Output coverage

| Scene | Native long intervals | Marked callbacks | Painted IDs | Observed IDs | Unconfirmed |
| --- | ---: | ---: | ---: | ---: | ---: |""")
for phase, title in enumerate(scenes):
    ids = {i for i, t in enumerate(marked, 1) if t["phase"] == phase}
    assert ids & seen
    long = sum(b["phase"] == phase and b["callback_ns"]-a["callback_ns"] > 12_500_000
               for a, b in zip(native, native[1:]))
    print(f"| {title} | {long} | {len(ids)} | {len(ids & painted)} | {len(ids & seen)} | {len(ids - seen)} |")
print(f"""
Of {len(marked)} marked callbacks, {len(painted)} reached the marker paint function.
The reader saw **{len(seen)}** distinct IDs. {len(painted-seen)} painted IDs remain
unconfirmed and {len(marked)-len(painted)} callbacks have no recorded paint.
The reader recorded {sum(u['accumulated']>1 for u in updates)} updates with multiple accumulated frames.
The new reader uses three staging textures and drains outstanding copies at exit.
Host load and the cost of the observer vary between runs.

The [standby trial](benchmarks/output-0.3.10/standby) kept the taller Island
surface allocated even when only the dock was visible. The reader observed
{len(trial_seen)} of {len(trial_ticks)} IDs in that run. A 325 ms callback gap
occurred while the observer was active. The trial did not establish a benefit,
so the release candidate retains the 68-pixel dock and resizes on first expansion.
The final build shares group keys within a draw and releases each retired
process icon once per inventory update.

## Long native intervals in 0.3.10

| Callback | Scene | Elapsed s | Gap ms |
| ---: | --- | ---: | ---: |""")
for i, (a, b) in enumerate(zip(native, native[1:]), 2):
    gap = (b["callback_ns"] - a["callback_ns"]) / 1e6
    if gap > 12.5:
        print(f"| {i} | {scenes[b['phase']]} | {b['callback_ns']/1e9:.3f} | {gap:.3f} |")

print("""
## The six long native intervals in 0.3.9

| Callback | Scene | Elapsed s | Gap ms |
| ---: | --- | ---: | ---: |""")
for i, (a, b) in enumerate(zip(old, old[1:]), 2):
    gap = (b["callback_ns"] - a["callback_ns"]) / 1e6
    if gap > 12.5:
        print(f"| {i} | {scenes[b['phase']]} | {b['callback_ns']/1e9:.3f} | {gap:.3f} |")

print("""
## The 27 unconfirmed IDs in the 0.3.9 marked run

The preceding and following gaps use callback timestamps. The last columns
show the nearest decoded IDs on either side of the gap and the accumulated
count on the next decoded update. Consecutive missing IDs share a bracket.

| ID | Scene | Time s | Before ms | After ms | Observed bracket | Accumulated |
| ---: | --- | ---: | ---: | ---: | --- | ---: |""")
missing = sorted(set(range(1, len(previous)+1)) - observed)
assert len(missing) == 27
accumulated = short = 0
for i in missing:
    t = previous[i-1]
    before = (t["callback_ns"]-previous[i-2]["callback_ns"])/1e6
    after = (previous[i]["callback_ns"]-t["callback_ns"])/1e6
    lo = max(u for u in observed if u < i)
    hi = min(u for u in observed if u > i)
    count = next(u["accumulated"] for u in samples if u["id"] == hi)
    accumulated += count > 1
    short += after < 1000/240
    print(f"| {i} | {scenes[t['phase']]} | {t['callback_ns']/1e9:.3f} | {before:.3f} | {after:.3f} | {lo}–{hi} | {count} |")
print(f"""
{accumulated} IDs precede an accumulated update. For {short} IDs the next callback
arrived in less than half a refresh period. These observations can overlap.
ID 476 coincides with the first expansion. The earlier capture had no paint log,
so no single cause can be assigned to these gaps. Missing markers are not a
count of dropped frames.

Replay both [old](benchmarks/output-0.3.9) and [new](benchmarks/output-0.3.10)
samples with `python scripts/interval-report.py`. See [hardware checks](RELEASING.md).""")

first_paint = {}
for paint in paints:
    first_paint.setdefault(paint["id"], paint["qpc"])
ticks_per_ms = (marked[-1]["qpc"] - marked[0]["qpc"]) * 1e6 / marked[-1]["callback_ns"]
assert ticks_per_ms > 0
print("""
## Time between marker paints in 0.3.10

The threshold is half a refresh period at 120 Hz. Each row uses the first
paint of an ID. The pair count excludes IDs without a following paint.

| Output status | Comparable pairs | Next paint under 4.17 ms | Median callback to paint ms |
| --- | ---: | ---: | ---: |""")
for title, group in (("Unconfirmed", painted-seen), ("Observed", seen)):
    pairs = [(first_paint[i+1]-first_paint[i])/ticks_per_ms for i in group if i+1 in painted]
    latency = [(first_paint[i]-marked[i-1]["qpc"])/ticks_per_ms for i in group]
    print(f"| {title} | {len(pairs)} | {sum(g<1000/240 for g in pairs)} | {median(latency):.3f} |")
print("""
This association cannot establish whether the compositor combined frames
or the observer missed them. GPUI paint is a CPU timestamp.

| Unconfirmed ID | Scene | Callback to paint ms | Next paint ms |
| ---: | --- | ---: | ---: |""")
for i in sorted(painted-seen):
    delay = (first_paint[i]-marked[i-1]["qpc"])/ticks_per_ms
    gap = f"{(first_paint[i+1]-first_paint[i])/ticks_per_ms:.3f}" if i+1 in painted else "—"
    print(f"| {i} | {scenes[marked[i-1]['phase']]} | {delay:.3f} | {gap} |")
