"""Replay the Island comparison, or archive three before/after runs with --record."""
from pathlib import Path
import csv
import gzip
import json
import math
import statistics
import sys

dock = "--dock" in sys.argv
project = Path(__file__).resolve().parents[1]
folder = project / "docs" / "benchmarks" / ("dock-0.3.5" if dock else "island-0.3.4")
labels = ("before", "after")
versions = ("0.3.4", "0.3.5") if dock else ("0.3.3", "0.3.4")
scenes = ("Dock magnification", "Island expansion", "Island page changes")


def collect():
    sessions = []
    machine = None
    for label, version in zip(labels, versions):
        for run in range(1, 4):
            path = project / "target" / (("dock-" if dock else "") + f"{label}-{run}")
            meta = json.loads(path.with_suffix(".json").read_text(encoding="utf-8-sig"))
            started = meta.pop("time")
            build = meta.pop("build")
            if dock and meta.get("pins") != 6:
                raise ValueError("Expected six pinned apps")
            if machine is None:
                machine = meta
            if machine != meta or not meta["privateDesktop"]:
                raise ValueError("Mismatch in host, GPU, refresh rate or desktop type")
            with path.with_suffix(".csv").open(encoding="utf-8-sig") as file:
                rows = list(csv.DictReader(file))
            sessions.append(dict(version=version, run=run, build=build, utc=started,
                                 frames=[[int(row[k]) for k in ("phase", "slot", "start_ns", "draw_ns")] for row in rows]))
    return dict(machine=machine, sessions=sessions)


def summarize(runs, phase):
    values = []
    late = 0
    for run in runs:
        frames = [r for r in run["frames"] if r[0] == phase]
        slots = [r[1] for r in frames]
        if not slots or slots != sorted(set(slots)) or slots[0] != 0 or slots[-1] >= 480:
            raise ValueError("Invalid timeline")
        for _, slot, start, duration in frames:
            values.append(duration / 1e6)
            late += (start + duration) * 120 > (slot + 1) * 1_000_000_000
    values.sort()
    missing = 480 * len(runs) - len(values)
    return statistics.median(values), values[math.ceil(0.95 * len(values)) - 1], missing, late


record = "--record" in sys.argv
archive = folder / "traces.json.gz"
data = collect() if record else json.loads(gzip.decompress(archive.read_bytes()))
machine = data["machine"]
print("# Dock magnification · 0.3.5\n" if dock else "# Activity Island performance · 0.3.4\n")
if dock:
    print("Both versions used the same six Windows app pins. No pinned app was launched.\n")
print(f"Windows {machine['os']} · {machine['cpu'].strip()} · {machine['gpu']['Name']} · "
      f"{machine['gpu']['CurrentRefreshRate']} Hz\n")
print("""Each build ran three times on a private Win32 desktop. Each run warmed up for
three seconds, then requested 480 slots per interaction at 120 Hz. The tables pool
1,440 slots per interaction per build. Draw times cover the state change and forced
GPUI draw on the UI thread. A miss is a skipped slot or a draw finishing after
its absolute 8.33 ms deadline, including scheduling delay. These timings do not
measure physical presentation at 120 Hz. The desktop had no user applications.

| Interaction | Build | Median ms | p95 ms | Skipped | Late | Total misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: |""")
for phase, name in enumerate(scenes):
    for version in versions:
        group = [s for s in data["sessions"] if s["version"] == version]
        if len(group) != 3 or len({s["build"] for s in group}) != 1:
            raise ValueError("Expected three runs of the same binary")
        mid, p95, skip, late = summarize(group, phase)
        print(f"| {name} | {version} | {mid:.3f} | {p95:.3f} | {skip} | {late} | {skip+late} |")
if dock:
    print("""
## Reproduction

Run `python scripts/island-report.py --dock` to replay the [recorded timings](benchmarks/dock-0.3.5/traces.json.gz).
For a new measurement, supply separate locked visual-tests builds to
`./scripts/compare-island.ps1 -Pinned -Before <0.3.4.exe> -After <0.3.5.exe>`.
This replaces the recorded archive. Both builds use the same alternating order
and six pins. The earlier Island report used a different desktop workload.
""")
else:
    print("""
## Reproduction

Run `python scripts/island-report.py` to read the [archived trace](benchmarks/island-0.3.4/traces.json.gz).
Each frame stores phase, slot, relative start and draw duration in nanoseconds.
The archive contains build hashes and timestamps. The ZIP uses the standard
release binary. Measurements use a separate locked build with visual-tests enabled.

From a source checkout, keep a copy of each locked visual-tests executable and run
`./scripts/compare-island.ps1 -Before <0.3.3.exe> -After <0.3.4.exe>` in PowerShell 7.
The runner checks both versions and alternates the order across three pairs.
The script replaces the recorded archive. Timing can vary with CPU frequency,
GPU load and desktop activity.

## Display validation

With Windows set to two 3840 × 2160 displays at 96 DPI, the private-desktop
test launched the packaged application four times. Each arrangement was sampled
three times. The expected client positions on this machine were as follows.

| Dock | Edge | Dock origin | Strip origin |
| --- | --- | --- | --- |
| First display | Top | 1380, 10 | 5235, 8 |
| First display | Bottom | 1380, 2034 | 5235, 2054 |
| Second display | Top | 5220, 10 | 1395, 8 |
| Second display | Bottom | 5220, 2034 | 1395, 2054 |

The dock measured 1080 × 68 and the secondary strip 1050 × 50 physical pixels.
The test calculates expected positions from the current work areas. Run
`python scripts/measure-isolated.py --mode displays` after packaging with at
least two monitors. The test leaves Windows primary display and scale unchanged.

Layout tests separately model removal, reconnection, primary reassignment and
100–200% scaling. The hidden native window test checks both dock edges and
the unused region after collapsing the Island. A physical cable change at
mixed DPI remains open in WIN-09.""")
if record:
    folder.mkdir(parents=True, exist_ok=True)
    archive.write_bytes(gzip.compress(json.dumps(data, separators=(",", ":")).encode(), mtime=0))
