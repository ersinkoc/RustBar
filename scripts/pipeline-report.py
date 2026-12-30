"""Replay Windows signal, UI scheduling and output traces without conflating the stages."""
from bisect import bisect_right
import gzip
import json
from pathlib import Path
from statistics import median

base = Path(__file__).resolve().parents[1] / "docs/benchmarks"
def load(name):
    return json.loads(gzip.decompress((base / name / "runs.json.gz").read_bytes()))

runs = load("pipeline-0.3.12")
clean = json.loads(gzip.decompress(
    (base / "pipeline-0.3.12/clean.json.gz").read_bytes()))
assert {r["mode"] for r in clean} == {"native", "marked"} and len(clean)==2
readback = json.loads(gzip.decompress(
    (base / "pipeline-0.3.12/readback.json.gz").read_bytes()))
assert {r["mode"] for r in readback} == {"native", "marked"} and len(readback)==2
assert len({r["host"]["binary"] for r in clean+readback}) == 1
old = [r for r in load("clock-0.3.11") if r["build"] == "0.3.11"]
assert {(r["build"], r["mode"], r["run"]) for r in runs} == {
    (v, m, n) for v in ("0.3.11", "0.3.12") for m in ("native", "marked") for n in (1, 2)}
assert len(runs) == 8
assert len({r["host"]["binary"] for r in runs if r["build"] == "0.3.11"}) == 1
runs.extend(clean+readback)
scenes = ["Dock", "Expansion", "Pages"]


def scale(t):
    assert t[0][1] == 0 and 11_900_000_000 < t[-1][1] < 12_000_000_000
    return (t[-1][2]-t[0][2])*1e6/t[-1][1]


def gaps(t):
    values = [(b[1]-a[1])/1e6 for a, b in zip(t, t[1:])]
    assert min(values) > 0
    return values


def p95(values):
    return sorted(values)[(len(values)*95-1)//100]


def coverage(r):
    ticks = r["ticks"]
    paints = {i:q for i, q in reversed(r["paint"])}
    seen = {i:q for q, _, i in reversed(r["output"]) if i}
    assert sorted(paints) == list(range(1, len(ticks)+1))
    assert seen and all(paints[i] <= stamp for i, stamp in seen.items())
    return paints, seen


def durations(events, start, end, rate):
    pending = None
    samples = []
    for q, key in events:
        if key == start:
            pending = q
        if key == end and pending is not None:
            samples.append((q, (q-pending)/rate))
            pending = None
    return samples


print("""# Windows frame delivery · 0.3.12

The two paired passes used the same 0.3.11 executable and a 3840 × 2160 secondary
display at 120 Hz. Each run covered four seconds each of dock magnification,
Island expansion and page changes after warm-up. CPU readings bracket each
run and do not measure average load. Run order reversed in pass two.

Pass one tests a single pending message per visible window. Pass two also
limits foreground task batches to 2 ms and requests multimedia scheduling
during animation. Pass three uses the final build without diagnostic writes during painting.
Pass four uses the same binary as pass three, reverses run order and
changes only the marked reader to a nonblocking 32-slot queue with
above-normal priority. Both are separate checks. Load was not controlled.
The native runs have no output reader. The marked runs use Desktop Duplication.

| Pass | Version | Mode | CPU % | Calls/s | p95 ms | Max ms | Over 12.5 ms | Unconfirmed / requested |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |""")
for r in runs:
    assert len(r["blanks"]) == 120 and 8 < median(r["blanks"]) < 9
    t = r["ticks"]
    dt = gaps(t)
    h = r["host"]
    count = "—"
    if r["mode"] == "marked":
        paint, seen = coverage(r)
        count = f"{len(paint)-len(seen)} / {len(paint)}"
    print(f"| {r['run']} | {r['build']} | {r['mode']} | {h['before']} → {h['after']} | {len(t)/12:.2f} | {p95(dt):.3f} | {max(dt):.3f} | {sum(g>12.5 for g in dt)} | {count} |")

print("""
The last two passes used identical application binaries. The final native run
had two long intervals compared with nine in the preceding run. CPU load
also changed. The reader runs only in marked tests, so it cannot explain the
native difference. The last marked run had no deferred maps and never filled
the buffer. The effect of the additional capacity cannot be isolated.
The Windows output measurements cannot establish optical panel delivery.

## Pipeline stages in the candidate

The probe records the clock worker returning, posting a message, the UI
receiving it, GPUI requesting a frame and the renderer entering and returning
from its draw call. Renderer time includes CPU submission and the Present
call. It does not measure optical emission or GPU completion. Merge counts
show ticks that arrived with a UI message already queued.

| Pass | Mode | Max wake gap ms | Merged | Dispatch p95 / max ms | Renderer p95 / max ms |
| --- | --- | ---: | ---: | ---: | ---: |""")
long_rows = []
for r in runs:
    if "events" not in r:
        continue
    ticks = r["ticks"]
    rate = scale(ticks)
    events = r["events"]
    assert events == sorted(events, key=lambda e:e[0]) and len(events) < 24576
    begin, stop = ticks[0][2], ticks[-1][2]
    active = [(q, k) for q, k in events if begin <= q <= stop]
    wake = [q for q, k in active if k == "wake"]
    merged = sum(k == "merged" for _, k in active)
    dispatch = [(q,d) for q,d in durations(events,"post","dispatch",rate) if begin <= q <= stop]
    render = [(q,d) for q,d in durations(events,"draw","returned",rate) if begin <= q <= stop]
    def pair(values):
        ms = [duration for _, duration in values]
        return f"{p95(ms):.3f} / {max(ms):.3f}"
    print(f"| {r['run']} | {r['mode']} | {max(b-a for a,b in zip(wake,wake[1:]))/rate:.3f} | {merged} | {pair(dispatch)} | {pair(render)} |")
    if r["mode"] != "native":
        continue
    for i, gap in enumerate(gaps(ticks), 1):
        if gap <= 12.5:
            continue
        left, right = ticks[i-1][2], ticks[i][2]
        def inside(samples):
            matches = [d for q,d in samples if left < q <= right]
            return f"{max(matches):.3f}" if matches else "—"
        n = bisect_right(wake,right)-bisect_right(wake,left)
        long_rows.append(f"| {r['run']} | {i+1} | {scenes[ticks[i][0]]} | {ticks[i][1]/1e9:.3f} | {gap:.3f} | {n} | {inside(dispatch)} | {inside(render)} |")
print("""
## Long native intervals in 0.3.12

For each interval the last columns show the longest dispatch and renderer
samples ending inside it. The stages can overlap. A dash means no sample ended there.

| Pass | Callback | Scene | Elapsed s | Gap ms | Wakes | Dispatch ms | Renderer ms |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |""")
print("\n".join(long_rows))

print("""
## Diagnostic writes and marker visibility

The first two passes still wrote marker diagnostics to redirected standard
error from the UI thread on IDs 20 and 600. The table shows the next
callback interval and the delay to painting each marker. The third pass
removes both writes. These probes are absent from unmarked runs.

| Pass | Version | After 20 ms | Paint 20 ms | After 600 ms | Paint 600 ms |
| --- | --- | ---: | ---: | ---: | ---: |""")
for r in runs:
    if r["mode"] != "marked":
        continue
    ticks = r["ticks"]
    paints, seen = coverage(r)
    intervals = gaps(ticks)
    values = []
    for i in [20, 600]:
        values += [intervals[i-1], (paints[i]-ticks[i-1][2])/scale(ticks)]
    print(f"| {r['run']} | {r['build']} | " + " | ".join(f"{n:.3f}" for n in values) + " |")
print("""
## Marker exceptions after removing synchronous log writes

| Pass | Missing ID | Scene | Callback to paint ms | Next paint ms |
| --- | ---: | --- | ---: | ---: |""")
for marked in [r for r in clean + readback if r["mode"] == "marked"]:
    ticks = marked["ticks"]
    paints, seen = coverage(marked)
    rate = scale(ticks)
    for i in sorted(paints.keys()-seen.keys()):
        delay = (paints[i]-ticks[i-1][2])/rate
        following = f"{(paints[i+1]-paints[i])/rate:.3f}" if i+1 in paints else "—"
        print(f"| {marked['run']} | {i} | {scenes[ticks[i-1][0]]} | {delay:.3f} | {following} |")
print("""
## Nonblocking readback

The queue is drained at shutdown. A full queue fails the test instead of silently
dropping samples. The following counts are based on the next decoded ID
after each gap. A shared bracket can contain multiple missing IDs.

| Pass | Unconfirmed | Next observation accumulated updates | Next paint under 4.17 ms | Reader updates with accumulation |
| --- | ---: | ---: | ---: | ---: |""")
for r in clean + readback:
    if r["mode"] != "marked":
        continue
    paints, seen = coverage(r)
    missing = sorted(paints.keys()-seen.keys())
    next_counts = {i:n for _,n,i in reversed(r["output"]) if i}
    clustered = sum(i+1 in paints and (paints[i+1]-paints[i])/scale(r['ticks']) < 1000/240 for i in missing)
    accumulated = sum(next_counts.get(min((k for k in seen if k>i), default=0),0)>1 for i in missing)
    print(f"| {r['run']} | {len(missing)} | {accumulated} | {clustered} | {sum(n>1 for _,n,_ in r['output'])} |")
print(f"""
[Pass four data](benchmarks/pipeline-0.3.12/readback.json.gz).
{next(run["reader"] for run in readback if run["mode"]=="marked")}

During the 42.06 ms native gap on pass three, a message waited 33.93 ms
for dispatch and the clock worker also had a 41.54 ms wake interval.
These intervals overlap. Their durations cannot be added or attributed to a
single cause. Pass three and four did not run the marked reader during native tests.
""")
print("""
## Archived 0.3.11 stalls

The 58.24 ms interval began at 11.000 s on the transition into System.
Both expansion runs also had a late callback at index 481. The older traces
lack wake and dispatch events. The timing identifies the transition but
cannot establish the cause. The marked runs are independent captures.

| Pass | Callback | Scene | Start s | End s | Gap ms |
| --- | ---: | --- | ---: | ---: | ---: |""")
for r in old:
    if r["mode"] != "native":
        continue
    t = r["ticks"]
    for i, gap in enumerate(gaps(t),1):
        if gap > 12.5:
            print(f"| {r['run']} | {i+1} | {scenes[t[i][0]]} | {t[i-1][1]/1e9:.5f} | {t[i][1]/1e9:.5f} | {gap:.3f} |")

print("""
## The twelve archived output IDs

The bracket is the interval between the first observations of the adjacent
IDs. All twelve reached the paint callback. A missing ID can reflect a
coalesced presentation or missed observation. The capture cannot distinguish them.

| Pass | ID | Scene | Callback to paint ms | Next paint ms | Output bracket ms |
| --- | ---: | --- | ---: | ---: | ---: |""")
count = 0
for r in old:
    if r["mode"] != "marked":
        continue
    t = r["ticks"]
    rate = scale(t)
    paints, seen = coverage(r)
    for i in sorted(paints.keys()-seen.keys()):
        count += 1
        print(f"| {r['run']} | {i} | {scenes[t[i-1][0]]} | {(paints[i]-t[i-1][2])/rate:.3f} | {(paints[i+1]-paints[i])/rate:.3f} | {(seen[i+1]-seen[i-1])/rate:.3f} |")
assert count == 12
print("""
IDs 476 and 477 crossed the expansion boundary in separate runs. IDs 477
and 888 took more than one 120 Hz period to reach paint. IDs 138, 255 and
888 were followed by another paint within half a period. These sets overlap.

Replay the [new traces](benchmarks/pipeline-0.3.12/runs.json.gz) and
[archived records](benchmarks/clock-0.3.11/runs.json.gz) with
`python scripts/pipeline-report.py`. See [release checks](RELEASING.md).""")
