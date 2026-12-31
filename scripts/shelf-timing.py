"""Audit the archived queue and event probes without accessing the desktop."""
import gzip
import json
from pathlib import Path
from statistics import median


def load(folder):
    archive = Path(__file__).resolve().parents[1] / "docs" / "benchmarks" / folder
    return json.loads(gzip.decompress((archive / "runs.json.gz").read_bytes()))


def intervals(run):
    times = run["ticks"]
    assert 11.9e9 < times[-1][1] < 12e9
    for i, (a, b) in enumerate(zip(times, times[1:]), 2):
        duration = (b[1] - a[1]) / 1e6
        assert duration > 0
        if duration > 12.5:
            yield i, duration, b[2] % 5937500 / 10000


def markers(run):
    paint = dict(run["paint"])
    samples = [(q, n, k) for q, n, k in run["output"] if k]
    assert sorted(paint) == list(range(1, len(run["ticks"]) + 1))
    assert samples and all(paint[k] <= q for q, n, k in samples)
    missed = sorted(paint.keys() - {k for q, n, k in samples})
    for k in missed:
        before = max((q for q, n, i in samples if i < k), default=None)
        after = next(((q, n) for q, n, i in samples if i > k), None)
        gap = f"{(after[0]-before)/10000:.3f}" if before and after else "—"
        later = f"{(paint[k+1]-paint[k])/10000:.3f}" if k+1 in paint else "—"
        delay = (paint[k] - run["ticks"][k-1][2]) / 10000
        yield k, delay, later, gap, after[1] if after else "—"


if __name__ == "__main__":
    prior = load("pacing-0.3.22")
    runs = load("shelf-0.3.23")
    assert len(runs) == 9
    assert len({r["host"]["binary"] for r in runs.values()}) == 2
    assert all(8 < median(r["blanks"]) < 9 for r in runs.values())
    print("""# Shelf release timing

    Two 12-second native runs per path in reverse order, followed by separate marked runs.
    The secondary ran at 3840 × 2160 and 120 Hz. Both displays ended at 60 Hz.
    The late threshold is strictly above 12.5 ms. The band counts intervals ending
    100–120 ms into a 593.75 ms period. Different system loads limit comparisons.

    | Build and clock | Callbacks | Late | In band | Peak ms | Unseen in marked run |
    | --- | ---: | ---: | ---: | ---: | ---: |""")
    for key, label in [("ship322-new", "Previous session 0.3.22"), ("ship323-old", "0.3.22 queue"),
                       ("ship323-new", "0.3.23 queue"), ("ship323-event", "0.3.23 event")]:
        source = prior if key.startswith("ship322") else runs
        pair = [source[f"{key}{i}.native"] for i in [1, 2]]
        marked = source[key + "1.marked"]
        for r in pair + [marked]:
            ref = prior["ship322-new1.native"] if "0.3.22" in label else runs["ship323-new1.native"]
            assert r["host"]["binary"] == ref["host"]["binary"]
            assert any(stage == "event" for _, stage in r["events"]) == ("event" in label)
        late = [row for r in pair for row in intervals(r)]
        peak = max((b[1]-a[1])/1e6 for r in pair for a,b in zip(r["ticks"],r["ticks"][1:]))
        band = sum(100 <= phase < 120 for _, _, phase in late)
        calls = sum(len(r["ticks"]) for r in pair)
        missing = list(markers(marked))
        print(f"| {label} | {calls} | {len(late)} | {band} | {peak:.3f} | {len(missing)} |")
        if source is prior:
            assert len(late) == 8 and [r[0] for r in missing] == [406, 482, 619, 1332]

    print("""
    ## Default queue intervals

    | Session | Pass | ID | Interval ms | Phase ms |
    | --- | ---: | ---: | ---: | ---: |""")
    for source, prefix in [(prior, "ship322"), (runs, "ship323")]:
        for i in (1, 2):
            for k, dt, phase in intervals(source[f"{prefix}-new{i}.native"]):
                print(f"| {prefix} | {i} | {k} | {dt:.3f} | {phase:.3f} |")

    print("""
    ## Markers absent from Desktop Duplication

    Every listed ID reached the paint probe. The output gap spans the nearest observed
    IDs on either side. Accumulated updates refer to the first later observation.
    No probe here establishes physical scanout or distinguishes every compositor drop
    from a missed capture.

    | Session | ID | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
    | --- | ---: | ---: | ---: | ---: | ---: |""")
    for source, prefix in [(prior, "ship322"), (runs, "ship323")]:
        for k, delay, later, gap, count in markers(source[prefix+"-new1.marked"]):
            print(f"| {prefix} | {k} | {delay:.3f} | {later} | {gap} | {count} |")
