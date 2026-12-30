"""Generate a Markdown benchmark report from scripts/measure.ps1 (Python 3.10+)."""
import csv
import gzip
import json
import math
import sys
from pathlib import Path
from statistics import median, mean

project = Path(__file__).resolve().parents[1]
recorded = "--recorded" in sys.argv
archive = project / "docs" / "benchmarks"
root = archive if recorded else project / "target" / "measure"
builds = set()


def rows(mode, name):
    path = root / mode / (name + ".csv")
    if recorded and name == "frames":
        handle = gzip.open(str(path) + ".gz", "rt", encoding="utf-8-sig")
    else:
        handle = path.open(encoding="utf-8-sig")
    with handle as file:
        return [{k: float(v.replace(",", ".")) for k, v in row.items()} for row in csv.DictReader(file)]


def stamps_valid(frames):
    return len(frames) > 1 and frames[0]["elapsed_ns"] < 18e9 and frames[-1]["elapsed_ns"] > 312e9


def summary(ns):
    ms = sorted(t / 1e6 for t in ns)
    return f"{median(ms):.3f} / {ms[math.ceil(0.95 * len(ms)) - 1]:.3f}"


print("# RustBar 0.3.1 performance measurements\n")
print("Run `./scripts/measure.ps1` from a source checkout in PowerShell 7, then `python scripts/report.py`. "
      "Results are local observations from an instrumented locked release build with the "
      "`visual-tests` feature. Each case uses a fresh profile with Orbit, standalone tray, "
      "audio monitoring and downloads disabled. Other desktop activity can affect timing.\n")
for mode in ("visible", "hidden", "motion"):
    info = json.loads((root / mode / "machine.json").read_text(encoding="utf-8-sig"))
    if mode == "visible":
        visible_info = info
    elif (info["os"], info["threads"], info["gpu"]) != (visible_info["os"], visible_info["threads"], visible_info["gpu"]):
        raise ValueError("The host or display configuration changed")
    builds.add(info["build"])
    if len(builds) > 1:
        raise ValueError("Use the same binary for all three workloads")
    if mode == "visible":
        print(f"Windows {info['os']} · {info['cpu'].strip()} · {info['threads']} logical processors.\n")
        for gpu in ([info["gpu"]] if isinstance(info["gpu"], dict) else info["gpu"]):
            print(f"{gpu['Name']} · {gpu['CurrentHorizontalResolution']} × {gpu['CurrentVerticalResolution']} · {gpu['CurrentRefreshRate']} Hz.\n")
    print(f"- {mode.title()} · {info['time']} · SHA-256 `{info['build']}`")
if visible_info.get("privateDesktop"):
    print("""
The recorded **visible** dock ran on a noninteractive Win32 desktop. The dock
was fully expanded to normal dock height, with no user windows on that desktop.
The **hidden** dock and **motion** trace ran on the interactive desktop. Window
count, composition and scheduling can differ. These figures evaluate the idle
target separately. They do not measure the effect of hiding the dock in isolation.

Two earlier visible runs on the interactive desktop ended before five minutes.
One recorded a GPUI reentrant borrow during input. The other ended without a
diagnostic. Neither contributes samples to the tables. The release includes a
tick deferral fix with a separate GPUI regression test.

To repeat the recorded configuration, run these from the source checkout.

```powershell
./scripts/measure.ps1 -Mode hidden
./scripts/measure.ps1 -Mode motion -Reuse
python scripts/measure-isolated.py --mode visible --reuse
python scripts/report.py
```""")
print("""
## Idle

After 15 seconds of warm-up, sample the process every five seconds for five minutes.
CPU is process time divided by wall time and logical processor count. The target is below
0.5%. Memory is the mean in MiB. GPU is cumulative engine running time for this PID
divided by elapsed time, summed across engines. It can include overlapping work.
Tree time covers CPU construction of the GPUI element tree. Intervals include time
waiting for a redraw. Both are median / nearest-rank p95 in milliseconds.

| Dock | Seconds | CPU | Target | Working set | Private | GPU | Redraws | Tree | Interval |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for mode in ("visible", "hidden"):
    samples = rows(mode, "idle")
    first, last = samples[0], samples[-1]
    seconds = last["sec"] - first["sec"]
    assert len(samples) == 61 and seconds >= 299.9 and min(r["engines"] for r in samples) > 0
    assert all(x["gpu100ns"] <= y["gpu100ns"] for x, y in zip(samples, samples[1:]))
    cpu = 100 * (last["cpu"] - first["cpu"]) / seconds / info["threads"]
    gpu = (last["gpu100ns"] - first["gpu100ns"]) / seconds / 1e5
    frames = [r for r in rows(mode, "frames") if 15e9 <= r["elapsed_ns"] < 315e9]
    assert stamps_valid(frames) and all(r["tucked"] == (mode == "hidden") for r in frames)
    stamps = [r["elapsed_ns"] for r in frames]
    print(f"| {mode.title()} | {seconds:.2f} | {cpu:.3f}% | {'Pass' if cpu < 0.5 else 'Miss'} "
          f"| {mean(r['working'] for r in samples)/2**20:.1f} | {mean(r['private'] for r in samples)/2**20:.1f} "
          f"| {gpu:.3f}% | {len(frames)} | {summary(r['tree_ns'] for r in frames)} "
          f"| {summary(b-a for a,b in zip(stamps, stamps[1:]))} |")
print("""
The hidden run fixes the actual dock in its tucked state after two seconds to exclude
pointer wakeups. This measures steady-state cost only.

## 120 Hz scheduling trace

After three seconds, each phase requests 480 slots over four seconds. Draw includes
the interaction update and a forced GPUI draw on the UI thread. Interval measures
the time between draw starts. Both are median / p95 milliseconds. A miss is a skipped
slot or a draw finishing past its absolute deadline, (slot + 1) × 1000 / 120 ms.
The 8.33 ms budget includes dispatch delay. These are CPU-side timestamps on a
60 Hz desktop. Physical presentation at 120 Hz remains unverified.

| Interaction | Draw | Interval | Drawn | Skipped | Late | Total misses / 480 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for i, name in enumerate(("Dock magnification", "Island expansion", "Island pages")):
    frames = [r for r in rows("motion", "motion") if r["phase"] == i]
    starts = [r["start_ns"] for r in frames]
    slots = [r["slot"] for r in frames]
    assert slots == sorted(set(slots)) and slots[0] == 0 and slots[-1] < 480
    skipped = 480 - len(frames)
    late = sum((r["start_ns"] + r["draw_ns"]) * 120 > (r["slot"]+1) * 1e9 for r in frames)
    print(f"| {name} | {summary(r['draw_ns'] for r in frames)} | {summary(b-a for a,b in zip(starts, starts[1:]))} "
          f"| {len(frames)} | {skipped} | {late} | {skipped + late} |")

print("""
## Replaying this sample

Run `python scripts/report.py --recorded` to recompute the tables from the
[recorded timings](benchmarks). The motion CSV stores the phase, requested slot,
relative start and draw duration in nanoseconds. The idle files contain counters
and compressed render timestamps. No screenshots, window titles, file paths or
notification contents are part of these samples. The measurements precede the
final visual refinements and GPUI tick deferral fix. Repeat the run before comparing future changes.
""")
if "--archive" in sys.argv and not recorded:
    for mode in ("visible", "hidden", "motion"):
        dest = archive / mode
        dest.mkdir(parents=True, exist_ok=True)
        for name in (["machine.json", "motion.csv"] if mode == "motion" else ["machine.json", "idle.csv", "frames.csv"]):
            data = (root / mode / name).read_bytes()
            if name == "frames.csv":
                (dest / (name + ".gz")).write_bytes(gzip.compress(data, mtime=0))
            else:
                (dest / name).write_bytes(data.replace(b"\r\n", b"\n"))
