"""Replay paired GPUI clocks and bracket every unobserved 0.3.10 marker."""
import csv
import gzip
import json
import math
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs/benchmarks"
runs = json.loads(gzip.decompress((base / "clock-0.3.11/runs.json.gz").read_bytes()))
phases = ("Dock", "Expansion", "Pages")
period = 1000 / 120


def inspect(ticks, paint, output):
    first = {}
    seen = {}
    for i, stamp in paint:
        assert 1 <= i <= len(ticks) and stamp >= ticks[i-1][2]
        first.setdefault(i, stamp)
    for stamp, count, i in output:
        if i:
            assert i in first and stamp >= first[i] and count > 0
            seen.setdefault(i, stamp)
    assert all(any(ticks[i-1][0] == phase for i in seen) for phase in range(3))
    return first, seen


def gaps(ticks):
    assert ticks[0][1] == 0 and 11_900_000_000 < ticks[-1][1] < 12_000_000_000
    result = [(b[1]-a[1])/1e6 for a, b in zip(ticks, ticks[1:])]
    assert min(result) > 0
    return result


def percentile(values):
    return sorted(values)[math.ceil(.95 * len(values))-1]


print("""# Compositor clock comparison · 0.3.11

Each 12-second run uses the same secondary 3840 × 2160 output at 120 Hz,
six pinned apps and three four-second interactions. The order reverses in
the second pass. Native runs do not read pixels. Marked runs use the same
Desktop Duplication reader and sequence strip on both builds. CPU percentages
are machine-wide samples before and after each run, not averages.
The first candidate predates the media and package icon changes. The second
includes them. The 0.3.10 reference binary is identical in both passes.

| Pass | Version | Mode | CPU % | Calls/s | Median ms | p95 ms | Max ms | Over 12.5 ms | Unconfirmed / requested |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
assert len(runs) == 8
assert len({r["host"]["binary"] for r in runs if r["build"] == "0.3.10"}) == 1
assert len({(r["build"], r["mode"], r["run"]) for r in runs}) == len(runs)
for r in runs:
    assert len(r["blanks"]) == 120 and 8 < median(r["blanks"]) < 9
    ticks = r["ticks"]
    values = gaps(ticks)
    missing = "—"
    if r["mode"] == "marked":
        first, seen = inspect(ticks, r["paint"], r["output"])
        assert len(first) == len(ticks)
        missing = f"{len(ticks)-len(seen)} / {len(ticks)}"
    h = r["host"]
    print(f"| {r['run']} | {r['build']} | {r['mode']} | {h['before']} → {h['after']} | "
          f"{len(ticks)/12:.2f} | {median(values):.3f} | {percentile(values):.3f} | "
          f"{max(values):.3f} | {sum(g>12.5 for g in values)} | {missing} |")

print("""
## Pooled results

Intervals are calculated within each run. Counts exclude the time between runs.

| Version | Native intervals over 12.5 ms | Native p95 ms | Native max ms | Marked IDs seen | Unconfirmed | Missing rate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for build in ("0.3.10", "0.3.11"):
    native = []
    observed = requested = 0
    for run in runs:
        if run["build"] != build:
            continue
        if run["mode"] == "native":
            native.extend(gaps(run["ticks"]))
        else:
            paints, seen = inspect(run["ticks"], run["paint"], run["output"])
            observed += len(seen)
            requested += len(paints)
    print(f"| {build} | {sum(g>12.5 for g in native)} | {percentile(native):.3f} | "
          f"{max(native):.3f} | {observed} | {requested-observed} | {(1-observed/requested)*100:.2f}% |")

print("""
## Remaining 0.3.11 outliers

The longest native gap increased in the first pass despite fewer late
callbacks. Compare both run orders above before drawing conclusions.

| Pass | Native callback | Scene | Elapsed s | Gap ms |
| --- | ---: | --- | ---: | ---: |""")
for run in runs:
    if run["build"] == "0.3.11" and run["mode"] == "native":
        ticks = run["ticks"]
        for i, dt in enumerate(gaps(ticks), 1):
            if dt > 12.5:
                print(f"| {run['run']} | {i+1} | {phases[ticks[i][0]]} | {ticks[i][1]/1e9:.3f} | {dt:.3f} |")
print("""
| Pass | Unconfirmed marker | Scene | Callback to paint ms | Next paint ms |
| --- | ---: | --- | ---: | ---: |""")
for run in runs:
    if run["build"] == "0.3.11" and run["mode"] == "marked":
        ticks = run["ticks"]
        first, seen = inspect(ticks, run["paint"], run["output"])
        frequency = (ticks[-1][2]-ticks[0][2])*1e6/ticks[-1][1]
        for i in sorted(first.keys()-seen.keys()):
            lag = (first[i]-ticks[i-1][2])/frequency
            following = f"{(first[i+1]-first[i])/frequency:.3f}" if i+1 in first else "—"
            print(f"| {run['run']} | {i} | {phases[ticks[i-1][0]]} | {lag:.3f} | {following} |")
print("""
The clock worker waits for the [Windows compositor clock](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-dcompositionwaitforcompositorclock).
It retries one early signal and falls back to DWM on failure. No timer
resolution changes or busy waiting are used. Short runs under changing
load cannot isolate the effect of scheduling from all other processes.
An output ID is evidence at the Windows desktop surface, not optical proof
of a panel refresh. An absent ID is inconclusive.

## Unconfirmed IDs in the archived 0.3.10 run

This section uses the [original capture](benchmarks/output-0.3.10) separately from the
paired runs. Paint delay measures the time from the GPUI callback to painting
the marker. The output bracket spans the first sightings of the preceding
and following IDs. It includes time when the desktop may have repeated an ID.
The time base is derived from the recorded performance counter.

| ID | Scene | Paint delay ms | Next paint ms | Output bracket ms | Timing observation |
| ---: | --- | ---: | ---: | ---: | --- |""")


def read(name):
    with (base / "output-0.3.10" / (name + ".csv")).open(encoding="utf-8-sig") as file:
        return [list(map(int, row)) for row in list(csv.reader(file))[1:]]


ticks = read("marked")
paint, seen = inspect(ticks, read("paint"), read("output"))
scale = (ticks[-1][2]-ticks[0][2])*1e6/ticks[-1][1]
absent = sorted(paint.keys()-seen.keys())
assert len(absent) == 33
for i in absent:
    delay = (paint[i]-ticks[i-1][2])/scale
    following = (paint[i+1]-paint[i])/scale
    bracket = (seen[i+1]-seen[i-1])/scale
    note = ("Paint delay > one period" if delay > period else
            "Under half a period" if following < period/2 else
            "Under one period" if following < period else "Expansion boundary")
    print(f"| {i} | {phases[ticks[i-1][0]]} | {delay:.3f} | {following:.3f} | {bracket:.3f} | {note} |")
short = lambda ids: sum(i+1 in paint and paint[i+1]-paint[i] < scale*period/2 for i in ids)
print(f"""
All 33 IDs reached the paint callback. For {short(absent)} of them another ID was
painted within half a refresh period, compared with {short(seen)} of the {len(seen)-1}
comparable observed pairs. ID 472 was at the first expansion. ID 600 had
a 70 ms paint delay. The remaining 13 had a following paint between half
and one period later. These timing observations do not prove any single cause.

Replay with `python scripts/clock-report.py` from the source checkout or portable
folder. [Paired records](benchmarks/clock-0.3.11/runs.json.gz) include build hashes,
counter samples and output IDs. [Previous records](benchmarks/output-0.3.10)
are unchanged.""")
