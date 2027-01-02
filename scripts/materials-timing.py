"""Replay callback and output records from the material studio comparison."""
from pathlib import Path
import runpy
from statistics import median

helpers = runpy.run_path(str(Path(__file__).with_name("shelf-timing.py")))
load, intervals, markers = (helpers[k] for k in ("load","intervals","markers"))
def first(stages, *names):
    return next((t for name,t in stages if name in names),None)


def fmt(t):
    return "—" if t is None else f"{t:.3f}"


print("""# Material studio timing

Each native pass is twelve seconds. The late threshold is strictly above
12.5 ms. The output probe runs separately. Pass A moved the synchronous
cloak check after delivery. This increased the paired late count and was
removed. Pass B restores the original cloak checks and requests a higher
relative priority for the UI thread during sustained high-refresh Playback.
The worker uses a separate registration throughout. Pass B also had more
late intervals than its control. Both experiments were removed. Pass C is
the release candidate with the original scheduling and cloak checks.

## Previous release

| Pass | ID | Interval ms | Phase ms | First wake ms | First offer or post ms | UI receipt ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
prior = load("drop-0.3.42")["fast"]
late = []
for i in [1,2]:
    r = prior[f"final342-new{i}.native"]
    for k,dt,phase in intervals(r):
        a,b = [v[2] for v in r["ticks"][k-2:k]]
        stages = [(name,(q-a)/10000) for q,name in r["events"] if a < q <= b]
        wake = first(stages,"wake")
        offer = first(stages,"offer","post")
        late.append((phase,wake,offer))
        ui = first(stages,"event","dequeue")
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {fmt(wake)} | {fmt(offer)} | {fmt(ui)} |")
assert len(late)==25 and all(100<=p<120 for p,_,_ in late)
assert sum(w>12.5 for _,w,_ in late)==10
print("""
All 25 intervals ended 100–120 ms into a recurring 593.75 ms period.
Ten exceeded the budget by the first worker wake. Moving a later window
query cannot recover these. The other fifteen crossed the threshold
after wake. These timestamps do not identify a single blocking call.

## Prior output samples

| ID | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: |""")
rows=list(markers(prior["final342-new1.marked"]))
assert [k for k,*_ in rows]==[60,274,325,487,557,629,699,810,842,900,912,984,1056,1268,1339,1410]
assert [k for k,*_,n in rows if n>1]==[699,810,1339]
for k,delay,later,gap,count in rows:
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
print("""
All sixteen IDs reached paint. IDs 60 and 1268 had a following paint
within two milliseconds. ID 842 took 18.060 ms to reach paint. The next
sample after 699, 810 and 1339 reported two accumulated updates. An
unseen marker cannot by itself establish a physical display drop.

## Paired 4K 120 Hz results

| Pass | Version | Late / intervals | Peak ms | In band | Unseen / painted | CPU before and after each native pass |
| --- | --- | ---: | ---: | ---: | ---: | --- |""")
runs=load("materials-0.3.43")
assert len(runs)==18 and len({r["host"]["binary"] for r in runs.values()})==4
assert all(8<median(r["blanks"])<9 for r in runs.values())
for series, prefix in [("A","final343-"),("B","priority343-"),("C","release343-")]:
    for key,version in [("old","0.3.42"),("new","0.3.43")]:
        a,b,m=[runs[prefix+key+s] for s in ("1.native","2.native","1.marked")]
        assert a["host"]["binary"]==b["host"]["binary"]==m["host"]["binary"]
        delays=list(intervals(a))+list(intervals(b))
        total=len(a["ticks"])+len(b["ticks"])-2
        peak=max((y[1]-x[1])/1e6 for run in (a,b) for x,y in zip(run["ticks"],run["ticks"][1:]))
        band=sum(100<=p<120 for _,_,p in delays)
        cpu=", ".join(f"{r['host']['before']} / {r['host']['after']}" for r in (a,b))
        print(f"| {series} | {version} | {len(delays)} / {total} | {peak:.3f} | {band} | {len(list(markers(m)))} / {len(m['paint'])} | {cpu} |")
print("""
The dock and Island ran with the default material. This does not measure
the additional glass effects. Load can vary between passes. Desktop output
sampling cannot certify physical scanout. Replay with
`python -X utf8 scripts/materials-timing.py`.""")

print("""
## Release callback detail

| Pass | ID | Interval ms | Phase ms | Wake ms | First handoff ms | UI receipt ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |""")
for i in [1,2]:
    r=runs[f"release343-new{i}.native"]
    for k,dt,phase in intervals(r):
        a,b=[t[2] for t in r["ticks"][k-2:k]]
        stages=[(name,(q-a)/10000) for q,name in r["events"] if a<q<=b]
        wake=fmt(first(stages,"wake"))
        handoff=fmt(first(stages,"offer","post"))
        receipt=fmt(first(stages,"event","dequeue"))
        print(f"| {i} | {k} | {dt:.3f} | {phase:.3f} | {wake} | {handoff} | {receipt} |")
print("""
## Release output detail

| ID | Callback to paint ms | Next paint ms | Output gap ms | Successor updates |
| ---: | ---: | ---: | ---: | ---: |""")
for k,delay,later,gap,count in markers(runs["release343-new1.marked"]):
    print(f"| {k} | {delay:.3f} | {later} | {gap} | {count} |")
