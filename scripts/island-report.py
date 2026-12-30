"""Replay the Island comparison, or archive three before/after runs with --record."""
from pathlib import Path
import csv
import gzip
import json
import math
import statistics
import sys

pacing = "--pacing" in sys.argv
timing = "--timing" in sys.argv or pacing
dock = "--dock" in sys.argv or timing
project = Path(__file__).resolve().parents[1]
folder = project / "docs" / "benchmarks" / ("dock-0.3.5" if dock else "island-0.3.4")
labels = ("before", "after")
versions = ("0.3.4", "0.3.5") if dock else ("0.3.3", "0.3.4")
if timing:
    folder = folder.parent / "timing-0.3.6"
    versions = ("0.3.5", "0.3.6")
if pacing:
    folder = folder.parent / "pacing-0.3.7"
    versions = ("0.3.6", "0.3.7")
prefix = "pacing-" if pacing else "timing-" if timing else "dock-" if dock else ""
scenes = ("Dock magnification", "Island expansion", "Island page changes")


def collect():
    sessions = []
    machine = None
    for label, version in zip(labels, versions):
        for run in range(1, 4):
            path = project / "target" / (prefix + f"{label}-{run}")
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
            if timing and label == "after":
                sessions[-1]["wake"] = [int(row["wake_ns"]) for row in rows]
    data = dict(machine=machine, sessions=sessions)
    if timing:
        meta = json.loads((project / f"target/{prefix}60.json").read_text(encoding="utf-8-sig"))
        if meta["build"] != sessions[-1]["build"] or meta["pins"] != 6:
            raise ValueError("The 60 Hz control must use the same release candidate")
        with (project / f"target/{prefix}60.csv").open(encoding="utf-8-sig") as file:
            data["control"] = [[int(row[k]) for k in ("phase", "slot", "start_ns", "draw_ns", "wake_ns")]
                               for row in csv.DictReader(file)]
    if pacing:
        meta = json.loads((project / "target/pacing-pool.json").read_text(encoding="utf-8-sig"))
        if meta["build"] != sessions[-1]["build"] or meta["pins"] != 6:
            raise ValueError("Pool control binary or fixture mismatch")
        with (project / "target/pacing-pool.csv").open(encoding="utf-8-sig") as file:
            data["pool"] = [[int(row[k]) for k in ("phase", "slot", "start_ns", "draw_ns", "wake_ns")]
                            for row in csv.DictReader(file)]
    return data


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
print("# Frame pacing · 0.3.7\n" if pacing else "# Frame timing · 0.3.6\n" if timing else "# Dock magnification · 0.3.5\n" if dock else "# Activity Island performance · 0.3.4\n")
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
if timing:
    print("""
## Where the frame budget went

Start delay measures the time between the scheduled slot and entering the UI
callback. It includes the timer, worker scheduling and UI dispatch. A late start
here means the deadline had already passed when drawing began. The last column
counts draws that consumed over 8.33 ms on their own.

| Interaction | Build | Start delay p95 ms | Start delay p99 ms | Late starts | Long draws |
| --- | --- | ---: | ---: | ---: | ---: |""")
    for phase, name in enumerate(scenes):
        for version in versions:
            samples = [(start / 1e6 - slot * 1000 / 120, duration / 1e6)
                       for run in data["sessions"] if run["version"] == version
                       for index, slot, start, duration in run["frames"] if index == phase]
            delays = sorted(t for t, _ in samples)
            p95, p99 = (delays[math.ceil(q * len(delays)) - 1] for q in (0.95, 0.99))
            print(f"| {name} | {version} | {p95:.3f} | {p99:.3f} | "
                  f"{sum(x >= 1000 / 120 for x in delays)} | {sum(d > 1000 / 120 for _, d in samples)} |")
    if "control" in data:
        print(f"""
## Worker wake and foreground dispatch

{"The 0.3.7 measurements record when the dedicated clock woke." if pacing else "Only 0.3.6 records the instant the background wait returns."} The first column
includes time spent waiting for a worker or for a previous slot to finish.
The second captures the delay between that timestamp and the UI callback.
Both show the 99th percentile at 120 Hz. The final column is a separate
60 Hz run of the same executable with 480 slots per scene and a 16.67 ms
deadline. The control is excluded from all 120 Hz totals.

| Interaction | Wake p99 ms | Dispatch p99 ms | 60 Hz misses / 480 |
| --- | ---: | ---: | ---: |""")
        for phase, name in enumerate(scenes):
            samples = [(wake / 1e6 - slot * 1000 / 120, (start - wake) / 1e6)
                       for run in data["sessions"] if run["version"] == versions[-1]
                       for (index, slot, start, _), wake in zip(run["frames"], run["wake"], strict=True)
                       if index == phase]
            p99 = [sorted(pair)[math.ceil(len(pair) * .99) - 1] for pair in zip(*samples)]
            control = [row for row in data["control"] if row[0] == phase]
            if len(control) < 400 or control[-1][2] < 7_800_000_000:
                raise ValueError("Missing or incomplete 60 Hz control")
            misses = 480 - sum((start + duration) * 60 <= (slot + 1) * 1_000_000_000
                               for _, slot, start, duration, _ in control)
            print(f"| {name} | {p99[0]:.3f} | {p99[1]:.3f} | {misses} |")
        totals = []
        for version in versions:
            runs = [s for s in data["sessions"] if s["version"] == version]
            totals.append(sum(sum(summarize(runs, phase)[2:]) for phase in range(3)))
        missed = [(wake * 120 >= (slot + 1) * 1_000_000_000,
                   start * 120 >= (slot + 1) * 1_000_000_000)
                  for run in data["sessions"] if run["version"] == versions[-1]
                  for (_, slot, start, duration), wake in zip(run["frames"], run["wake"], strict=True)
                  if (start + duration) * 120 > (slot + 1) * 1_000_000_000]
        print(f"""
## Interpretation

At the 120 Hz target, {versions[0]} missed {totals[0]} deadlines and {versions[1]} missed
{totals[1]} out of 4,320. Of the late draws on {versions[1]}, the worker returned after
the deadline in {sum(w for w, _ in missed)} cases. In {sum(u and not w for w, u in missed)}
more cases the deadline passed before the UI callback started. A late start
does not identify the cause of the delay. Host load, Windows scheduling and
the synthetic benchmark itself can contribute. Repeat on an idle machine
with a native 120 Hz display before drawing conclusions about presentation.
""")
    if pacing:
        print("""
## Clock control

The shipping app uses GPUI display callbacks. The forced workload in the
visual build used a pool task per slot on 0.3.6 and a dedicated deadline
worker on 0.3.7. The change in missed deadlines includes both application
and measurement changes. A separate 0.3.7 run restores the earlier pool
timer on the same binary. It is excluded from all paired totals.

| Original pool clock on 0.3.7 | Median ms | p95 ms | Misses / 480 |
| --- | ---: | ---: | ---: |""")
        for phase,name in enumerate(scenes):
            mid, p95, skip, late = summarize([dict(frames=[row[:4] for row in data["pool"]])], phase)
            print(f"| {name} | {mid:.3f} | {p95:.3f} | {skip+late} |")
        print("""
## Reproduction

Run `python scripts/island-report.py --pacing` to replay the [raw trace](benchmarks/pacing-0.3.7/traces.json.gz).
To replace it, build both versions with `cargo build --release --locked --features visual-tests`
and run `./scripts/compare-island.ps1 -Pacing -Before <0.3.6.exe> -After <0.3.7.exe>`.
This is a CPU scheduling test. It does not record physical scanout or GPU presentation.
""")
    else:
        print("""
## Reproduction

Run `python scripts/island-report.py --timing` to replay the [raw trace](benchmarks/timing-0.3.6/traces.json.gz).
To replace it, build both revisions with `cargo build --release --locked --features visual-tests`
and keep separate executables. Run `./scripts/compare-island.ps1 -Timing -Before <0.3.5.exe> -After <0.3.6.exe>`.
The order reverses in the middle pair. No late samples are discarded.
""")
elif dock:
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
