"""Reproduce the RustBar UI-thread timing and marker review from captured counters."""
import gzip
import json
from pathlib import Path
from statistics import median


def load(name):
    archive = Path(__file__).resolve().parents[1] / "docs/benchmarks" / name / "runs.json.gz"
    return json.loads(gzip.decompress(archive.read_bytes()))


archive = [r for r in load("dispatch-0.3.14") if r["run"] == 4]
runs = load("queue-0.3.15")
assert len(archive) == 2 and len(runs) == 8
for number in {r["run"] for r in runs}:
    pair = [r for r in runs if r["run"] == number]
    assert len(pair) == 2 and {r["mode"] for r in pair} == {"native", "marked"}
    assert len({r["host"]["binary"] for r in pair}) == 1
assert len({r["host"]["binary"] for r in archive+runs if r["build"] == "0.3.14"}) == 1

print("""# UI queue and output at 120 Hz

A native run measures callbacks for four seconds of dock motion, four of Island expansion and four of page transitions. A separate marked run adds a Desktop Duplication reader. Both use a 3840 × 2160 secondary display at 120 Hz with the primary at 60 Hz. CPU samples bracket each run. Sequential runs do not control background load.

| Build | Mode | CPU % | Calls | Median ms | p95 ms | Peak ms | Over 12.5 ms | Unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
rows = []
outputs = []
phases = []
periods = []
queue = []
for r in archive+runs:
    old = r in archive
    name = r["build"] + (" archive" if old else " run " + str(r["run"]))
    ticks = r["ticks"]
    assert ticks[0][1] == 0 and 11.9e9 < ticks[-1][1] < 12e9
    rate = (ticks[-1][2]-ticks[0][2])*1e6/ticks[-1][1]
    gaps = [(b[1]-a[1])/1e6 for a, b in zip(ticks, ticks[1:])]
    assert min(gaps) > 0
    late = [i for i, dt in enumerate(gaps, 2) if dt > 12.5]
    events = [(q, s) for q, s in r["events"] if ticks[0][2] <= q <= ticks[-1][2]]
    assert [s for q, s in events if s in ("clip", "resize")] == ["clip"] * 8
    if r["build"] == "0.3.15":
        assert {"input-start", "input-end", "tasks-start", "tasks-end"} <= {s for q, s in events}
    if not old:
        phases.extend(ticks[i-1][2] for i in late)
    distances = [(ticks[j-1][1]-ticks[i-1][1])/1e6 for i, j in zip(late,late[1:])]
    # Exploratory hypothesis from the first two candidate runs. Never filter
    # or correct callbacks using the candidate period.
    residuals = [abs(dt - max(1, round(dt / 593.75)) * 593.75) for dt in distances]
    if residuals:
        periods.append(f"| {name} | {r['mode']} | {len(residuals)} | {sum(v <= 12.5 for v in residuals)} | {median(residuals):.2f} |")
    if r["build"] == "0.3.15":
        starts = [q for q, s in events if s == "tasks-start"]
        ends = [q for q, s in events if s == "tasks-end"]
        promoted = sum(s == "promoted" for q, s in events)
        overlaps = sum(any(max(ticks[i-2][2], q) < min(ticks[i-1][2], end) for q, end in zip(starts, ends)) for i in late)
        assert len(starts) == len(ends) and all(a <= b for a,b in zip(starts,ends))
        queue.append(f"| {name} | {r['mode']} | {len(starts)} | {promoted} | {overlaps} |")
    unseen = "—"
    if r["mode"] == "marked":
        paint = dict(reversed(r["paint"]))
        seen = [(q, n, i) for q, n, i in r["output"] if i]
        assert seen and sorted(paint) == list(range(1, len(ticks)+1))
        assert all(paint[i] <= q for q, n, i in seen)
        missing = sorted(paint.keys() - {i for q, n, i in seen})
        if old:
            assert missing == [509]
        unseen = len(missing)
        for i in missing:
            a = next((p for p in reversed(seen) if p[2] < i), None)
            b = next((p for p in seen if p[2] > i), None)
            span = f"{(b[0]-a[0])/rate:.2f}" if a and b else "—"
            next_paint = f"{(paint[i+1]-paint[i])/rate:.2f}" if i+1 in paint else "—"
            outputs.append(f"| {name} | {i} | {(paint[i]-ticks[i-1][2])/rate:.2f} | {next_paint} | {a[2] if a else '—'} / {b[2] if b else '—'} | {span} |")
    elif old:
        assert late == [188, 1328]
    for i in late:
        prev, q = ticks[i-2][2], ticks[i-1][2]
        stamps = {s: stamp for stamp, s in events if prev < stamp <= q}

        def delta(start, end):
            a, b = stamps.get(start), stamps.get(end)
            return f"{(b-a)/rate:.2f}" if a and b and b >= a else "—"

        rows.append(f"| {name} | {r['mode']} | {i} | {gaps[i-2]:.2f} | {delta('post','dispatch')} | {delta('dispatch','request')} | {delta('input-start','input-end')} |")
    cpu = r["host"]
    p95 = sorted(gaps)[(len(gaps)*95-1)//100]
    print(f"| {name} | {r['mode']} | {cpu['before']}/{cpu['after']} | {len(ticks)} | {median(gaps):.2f} | {p95:.2f} | {max(gaps):.2f} | {len(late)} | {unseen} |")

print("""
## Late callbacks and the archived 509 marker

The time from posting to dispatch includes Windows scheduling and queued UI work. An em dash indicates missing or unordered timestamps. The input column measures Direct Manipulation update and pending input handling.

| Build | Mode | ID | Interval ms | Post to dispatch ms | Dispatch to request ms | Input ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(rows))
print("""
## Marker review

| Build | ID | Call to paint ms | Next paint ms | Adjacent IDs | Reader gap ms |
| --- | ---: | ---: | ---: | --- | ---: |""")
print("\n".join(outputs))
print("""
## Foreground batches

An overlap means some part of a foreground batch ran between successive callbacks. It does not by itself establish the cause of the delay.

| Build | Mode | Batches | Ticks promoted | Long intervals with overlap |
| --- | --- | ---: | ---: | ---: |""")
print("\n".join(queue))
print("""
## Recurrence check

The early captures suggested a spacing of about 71.25 refresh intervals. Each row compares consecutive long intervals with the nearest positive multiple of 593.75 ms. Runs with fewer than two long intervals have no distances. The 12.5 ms tolerance and candidate period are exploratory and do not establish a driver or hardware cause.

| Build | Mode | Distances | Within tolerance | Median error ms |
| --- | --- | ---: | ---: | ---: |""")
print("\n".join(periods))
control = json.loads((Path(__file__).resolve().parents[1] / "docs/benchmarks/queue-0.3.15/timer.json").read_text())
freq = control["frequency"]
samples = control["ticks"]
assert freq == 10_000_000 and control["target_us"] == 2000
assert all(a < b for a, b in zip(samples, samples[1:]))
assert samples[0] > max(phases)
waits = [((b-a)*1000/freq, b) for a,b in zip(samples,samples[1:])]
slow = [b for dt,b in waits if dt > 5]


def phase(q):
    return q*1000/freq % 593.75


def in_band(q):
    return 100 <= phase(q) < 120


print(f"""
## Independent Windows timer

With RustBar closed and both displays back at 60 Hz, a separate PowerShell process armed a one-shot high-resolution timer for 2 ms after each completion for 12 seconds. The measurement includes scheduling and loop overhead. It recorded {len(samples):,} timestamps. The longest interval was {max(dt for dt, q in waits):.2f} ms.

In the eight same-session application runs, all {len(phases)} long intervals ended between {min(map(phase,phases)):.2f} and {max(map(phase,phases)):.2f} ms modulo 593.75 ms on the performance counter. In the independent control, {sum(map(in_band,slow))} of {len(slow)} intervals above 5 ms ended in the 100–120 ms band. The control demonstrates a similar timing pattern without RustBar. It does not identify a cause or justify excluding any long intervals.

The period and band are exploratory and tied to this recording session. Different boot sessions cannot be compared by absolute counter phase. Run the independent probe with `./scripts/test-clock-floor.ps1`. Its default output goes to the local target directory.
""")
print("""
The archived clock posted on time for 188, followed by 7.65 ms before dispatch. Callback 1328 combined a later wake with 3.44 ms of dispatch delay. In the independent marked run, 509 waited 4.92 ms before dispatch and reached paint. A successor followed 3.02 ms later. The reader observed 508 and 510 with no sample of 509 in between. The trace cannot distinguish a superseded frame from an unobserved one.

Version 0.3.15 checks for one pending clock tick before executing a foreground task batch and yields between runnables at 500 microseconds. The budget cannot interrupt an individual runnable. Run 1 repeats the 0.3.14 control. Run 2 introduces queue scheduling. Run 3 also requests unthrottled execution during motion. Run 4 removes that request and checks the pending flag before probing the queue. All recorded Island transitions used clipping. Physical display scanout remains unmeasured.

Replay with `python scripts/queue-report.py` from the repository root.""")
