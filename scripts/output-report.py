"""Compare RustBar callback IDs with decoded secondary-output markers."""
import csv
import json
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs/benchmarks/output-0.3.9"


def rows(name):
    with (base / name).open(encoding="utf-8-sig") as file:
        return [{k: int(v) for k, v in row.items()} for row in csv.DictReader(file)]


def measure(label):
    ticks = rows(label + ".csv")
    blanks = json.loads((base / (label + ".json")).read_text(encoding="utf-8-sig"))
    assert len(blanks) == 120 and 8 < median(blanks) < 9
    assert ticks[0]["callback_ns"] == 0 and ticks[-1]["callback_ns"] > 11_900_000_000
    assert {t["phase"] for t in ticks} == {0, 1, 2}
    gaps = [(b["callback_ns"] - a["callback_ns"]) / 1e6 for a, b in zip(ticks, ticks[1:])]
    assert min(gaps) > 0
    print(f"| {label.title()} | {len(ticks)} | {len(ticks)/12:.2f} | {median(blanks):.3f} | "
          f"{median(gaps):.3f} | {max(gaps):.3f} | {sum(g>12.5 for g in gaps)} |")
    return ticks


print("""# Secondary display verification · 0.3.9

Windows reported 3840 × 2160 at 120 Hz during both 12-second runs. The primary
display stayed at 60 Hz. Each run used six pins and a three-second warm-up.
Only the marked run used Desktop Duplication. The [previous diagnostic run](PRESENTATION.md)
had 11 intervals above 12.5 ms. Different instrumentation and host load limit comparisons.

| Run | Callbacks | Per second | VBlank median ms | Interval median ms | Max ms | Over 12.5 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
native = measure("native")
marked = measure("marked")
updates = rows("output.csv")
assert all(a["qpc"] <= b["qpc"] for a, b in zip(updates, updates[1:]))
seen = {r["id"] for r in updates if r["id"]}
assert seen and min(seen) >= 1 and max(seen) <= len(marked)
print("""
| Scene | Native gaps over 12.5 ms | Marked IDs requested | Seen on output | Unconfirmed |
| --- | ---: | ---: | ---: | ---: |""")
for phase, name in enumerate(("Dock", "Island expansion", "Island pages")):
    gaps = sum(b["phase"] == phase and b["callback_ns"] - a["callback_ns"] > 12_500_000
               for a, b in zip(native, native[1:]))
    ids = {i for i, t in enumerate(marked, 1) if t["phase"] == phase}
    assert ids & seen
    print(f"| {name} | {gaps} | {len(ids)} | {len(ids & seen)} | {len(ids - seen)} |")
print(f"""
The reader observed **{len(seen)} of {len(marked)}** distinct callback IDs.
**{len(marked)-len(seen)}** remain unconfirmed. Windows reported
{sum(r['accumulated'] > 1 for r in updates)} updates containing multiple accumulated frames.

A test-only 96 × 24 strip encodes a sequence number, signature and complement.
The reader maps only this region, decodes the ID and saves timestamps and
counts. Zero means no valid code. Repeated IDs count once. Unconfirmed IDs
can reflect coalesced draws, presentation loss or missed observations.
[Desktop Duplication](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/ns-dxgi1_2-dxgi_outdupl_frame_info)
measures Windows output. Physical panel emission requires an external measurement.

Replay [recorded samples](benchmarks/output-0.3.9) with `python scripts/output-report.py`.
See [release checks](RELEASING.md) to reproduce on hardware.""")
