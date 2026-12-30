"""Report GPUI callback intervals and the display's independent vertical blank sample."""
import csv
import json
import math
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parents[1] / "docs" / "benchmarks" / "native-0.3.7"
print("# Activity Island on a 4K 120 Hz display\n")
print("""Two 0.3.7 visual builds ran on the same secondary display. Both used the
same six app pins, a three-second warm-up, no forced draws and no benchmark
timer. Each run covered four seconds of dock magnification, four seconds of
Island expansion and four seconds of page changes. The test clock follows
GPUI's next-frame callbacks. The renderer does not take input focus.

Windows reported 3840 × 2160 at 120 Hz during each test. A separate sample
of 120 vertical blank waits checked the adapter output. Windows returned
to the original 3840 × 2160 at 60 Hz after each run.

| Window policy | VBlank median | Callbacks in 12 s | Callbacks/s | Median interval | p95 interval | Gaps over 12.5 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
details = []
for key, label in (("default", "Default inactive cap"), ("fixed", "Compositor pacing")):
    with (root / (key + ".csv")).open(encoding="utf-8-sig") as file:
        rows = list(csv.DictReader(file))
    for phase, scene in enumerate(("Dock magnification", "Island expansion", "Island pages")):
        ticks = [int(row["callback_ns"]) / 1e6 for row in rows if int(row["phase"]) == phase]
        intervals = sorted(y-x for x,y in zip(ticks, ticks[1:]))
        details.append(f"| {scene} | {label} | {len(ticks)} | {len(ticks)/4:.2f} | {median(intervals):.3f} | {intervals[math.ceil(0.95 * len(intervals))-1]:.3f} |")
    times = [int(row["callback_ns"]) / 1e6 for row in rows]
    vertical = json.loads((root / (key + ".json")).read_text(encoding="utf-8-sig"))
    assert len(vertical) == 120 and 7.5 < median(vertical) < 9
    assert {row["phase"] for row in rows} == {"0", "1", "2"}
    assert times[0] == 0 and 11900 < times[-1] < 12000
    gaps = sorted(y - x for x, y in zip(times, times[1:]))
    assert gaps[0] > 0
    print(f"| {label} | {median(vertical):.3f} ms | {len(times)} | {len(times)/12:.2f} | "
          f"{median(gaps):.3f} ms | {gaps[math.ceil(0.95*len(gaps))-1]:.3f} ms | {sum(g>12.5 for g in gaps)} |")
print("""
| Scene | Window policy | Callbacks | Callbacks/s | Median ms | p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |""")
print("\n".join(details))
print("""
The threshold is 1.5 refresh periods. An interval over it is a delayed
callback, not a count of lost presentations. Neither the callback probe
nor vertical blank waits can establish that every GPU frame was presented.

The default window capped inactive callbacks at 33,333 µs. RustBar now
keeps the dock unfocused and follows compositor frame requests. Power and
thermal limits remain in place. The noninteractive [forced workload](PACING.md)
measures a different path.

Run `python scripts/native-report.py` to replay the [recorded samples](benchmarks/native-0.3.7).
The callback CSV files contain phase and nanoseconds since the first callback.
The JSON files contain consecutive vertical blank intervals in milliseconds.
""")
