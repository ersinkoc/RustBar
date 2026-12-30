"""Replay a native swap chain trace separately from synthetic deadline tests."""
import csv
import json
import gzip
import math
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parents[1] / "docs/benchmarks/presentation-0.3.8"


def rows(name):
    with (root / name).open(encoding="utf-8-sig") as file:
        return [{k: int(v) for k, v in row.items()} for row in csv.DictReader(file)]


callbacks = rows("native.csv")
blanks = json.loads((root / "blank.json").read_text(encoding="utf-8-sig"))
assert len(blanks) == 120 and 8 < median(blanks) < 9
first = callbacks[0]["qpc"]
frequency = 10_000_000
end = first + 12 * frequency
assert callbacks[0]["callback_ns"] == 0 and callbacks[-1]["callback_ns"] > 11_900_000_000
for c in callbacks:
    assert abs((c["qpc"] - first) * 100 - c["callback_ns"]) < 1_000_000
frames = [r for r in rows("dxgi.csv") if first <= r["qpc"] < end]
assert all(r["present_status"] == 0 for r in frames)
assert all(a["submitted"] + 1 == b["submitted"] for a, b in zip(frames, frames[1:]))
valid = [r for r in frames if r["status"] == 0 and r["presented"] >= frames[0]["submitted"]]
assert valid and all(0 < r["presented"] <= r["submitted"] for r in valid)
ids = {r["presented"] for r in valid}
gaps = sorted((b["callback_ns"] - a["callback_ns"]) / 1e6 for a, b in zip(callbacks, callbacks[1:]))
assert gaps[0] > 0
print(f"""# Windows presentation trace · 0.3.8

The same 12-second sequence ran on the secondary 3840 × 2160 display at 120 Hz.
The median of 120 vertical blank waits was {median(blanks):.3f} ms. Both displays
were back at 60 Hz after capture. The [previous run](NATIVE.md) had 17 intervals
over 12.5 ms. This instrumented run had **{sum(g > 12.5 for g in gaps)}**.
The probes differ and both runs are short.

| Metric | Measurement |
| --- | ---: |
| GPUI callbacks | {len(callbacks)} ({len(callbacks)/12:.2f}/s) |
| Median interval | {median(gaps):.3f} ms |
| p95 interval | {gaps[math.ceil(.95*len(gaps))-1]:.3f} ms |
| Longest interval | {max(gaps):.3f} ms |
| Successful DXGI Present calls | {len(frames)} |
| Unavailable statistics samples | {sum(r["status"] != 0 for r in frames)} |
| Distinct in-window PresentCount values observed | {len(ids)} |

| Four-second window | Callbacks | Present calls | Distinct reported IDs within window |
| --- | ---: | ---: | ---: |""")
for phase, title in enumerate(("Dock", "Island expansion", "Island pages")):
    segment = [r for r in frames if (r["qpc"] - first) // (4 * frequency) == phase]
    seen = {r["presented"] for r in segment if r["status"] == 0 and r["presented"] >= segment[0]["submitted"]}
    print(f"| {title} | {sum(c['phase']==phase for c in callbacks)} | {len(segment)} | {len(seen)} |")
print("""
The diagnostic build samples [DXGI frame statistics](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_frame_statistics)
after each Present on RustBar's own swap chain. A 10 MHz performance counter
aligns callbacks with submissions. PresentCount may repeat or jump. A sample
can refer to an earlier submission. The table excludes invalid samples and
IDs from before each window. Observed IDs are a lower bound. This trace
does not establish 120 unique displayed frames per second or a drop count.

Run `python scripts/build-dxgi.py` from the source checkout. With a secondary
display already at 120 Hz, run `./scripts/check-refresh.ps1 -Binary target/rustbar-dxgi.exe`.
The probe uses a temporary renderer copy under target. The shipping build
uses the original locked dependency. Replay the [data](benchmarks/presentation-0.3.8)
with `python scripts/presentation-report.py`.

## Forced draws

Three isolated runs each requested 480 slots per scene at 120 Hz on a 60 Hz desktop.
The [0.3.7 baseline](PACING.md) missed 25 of 4,320 deadlines in an earlier session.
The new runs buffer trace output and adjust worker scheduling, so this is not
a controlled estimate of the shipping change alone.

| Scene | Skipped | Late draws | Total misses |
| --- | ---: | ---: | ---: |""")
initial = json.loads(gzip.decompress((root / "initial.json.gz").read_bytes()))
metadata = [json.loads((root / f"run-{n}.json").read_text(encoding="utf-8-sig")) for n in range(1, 4)]
assert len({m["build"] for m in metadata}) == 1
assert all(m["pins"] == 6 and m["privateDesktop"] and m["gpu"]["CurrentRefreshRate"] == 60 for m in metadata)
assert all(m["machine"]["build"] != metadata[0]["build"] for m in initial)
runs = [rows(f"run-{n}.csv") for n in range(1, 4)]
total = 0
for phase, name in enumerate(("Dock", "Island expansion", "Island pages")):
    skipped = late = 0
    for run in runs:
        group = [r for r in run if r["phase"] == phase]
        slots = [r["slot"] for r in group]
        assert slots == sorted(set(slots)) and slots[0] == 0 and slots[-1] < 480
        skipped += 480 - len(group)
        late += sum((r["start_ns"] + r["draw_ns"]) * 120 > (r["slot"] + 1) * 1_000_000_000 for r in group)
    total += skipped + late
    print(f"| {name} | {skipped} | {late} | {skipped+late} |")
print(f"\nTotal missed deadlines were **{total} of 4,320**. Reproduce with `./scripts/measure-presentation.ps1`.")

prior = sum(1440 - len(run["rows"]) + sum(
    (int(r["start_ns"]) + int(r["draw_ns"])) * 120 > (int(r["slot"]) + 1) * 1_000_000_000
    for r in run["rows"]) for run in initial)
print(f'''
The [first 0.3.8 trial](benchmarks/presentation-0.3.8/initial.json.gz) missed {prior} deadlines.
The final benchmark arms the next timer before drawing and drains any stale
wake after an overrun. This changes only the forced workload. Native playback
continues to use GPUI callbacks. The native diagnostic build predates the
benchmark change and the final dashboard layout checks.''')
