"""Audit both 0.3.21 native passes, their marked counterpart and the 0.3.22 clocks."""
from pathlib import Path
import gzip
import json
from statistics import median

root = Path(__file__).resolve().parents[1]
def read(folder):
    source = root / "docs" / "benchmarks" / folder / "runs.json.gz"
    return json.loads(gzip.decompress(source.read_bytes()))

prior = read("wake-0.3.21")["runs"]
runs = read("pacing-0.3.22")

def gaps(r):
    ticks = r["ticks"]
    assert 11.9e9 < ticks[-1][1] < 12e9
    values = [(b[1]-a[1])/1e6 for a,b in zip(ticks,ticks[1:])]
    assert min(values)>0
    return values

def output(r):
    paint = dict(reversed(r["paint"]))
    reader = [(q,n,k) for q,n,k in r["output"] if k]
    assert sorted(paint)==list(range(1,len(r["ticks"])+1))
    assert reader and all(paint[k]<=q for q,n,k in reader)
    return paint,reader,sorted(paint.keys()-{k for q,n,k in reader})

print("""# 4K frame timing and event delivery

All passes use a 3840 × 2160 secondary at 120 Hz and the existing 12-second animation. The primary stayed at 60 Hz. Both screens were verified at 60 Hz after the comparison. The threshold is strictly above 12.5 ms. The two CPU readings bracket each pass. Host load varies independently. Native counts and separate Desktop Duplication observations measure different stages.

## Clock comparison

Pilot compares both event implementations before the user interface changes. Release compares the two standard builds and the revised event option. The two native passes for each path reverse the order. The standard path uses the Windows message queue. The revised optional path retains a signal arriving between drawing and waiting. Either the UI claims it or the following tick transfers it to the queue. An event left signaled after a transfer cannot itself trigger a second draw.

| Series | Version | Clock | Mode | CPU % | Calls | p95 ms | Peak ms | Late | Events | Fallbacks | Unseen |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
assert len(runs)==15 and len({r["ticks"][0][2] for r in runs.values()})==15
assert len({r["host"]["binary"] for r in runs.values()})==3
summary={}
for name,r in runs.items():
    host=r["host"]
    version="0.3.21" if "-old" in name else "0.3.22"
    series="Pilot" if name.startswith("pilot") else "Release"
    path="Event" if "event" in name else "Queue"
    if version=="0.3.21":
        assert host["binary"]==prior["ship321-new1.native"]["host"]["binary"]
    elif series=="Release":
        assert host["binary"]==runs["ship322-new1.native"]["host"]["binary"]
    mode=name.split(".")[-1]
    t=r["ticks"]
    assert 8<median(r["blanks"])<9
    stages=[s for q,s in r["events"] if t[0][2]<q<=t[-1][2]]
    events=stages.count("event")
    assert bool(events)==(path=="Event")
    d=gaps(r)
    late=sum(g>12.5 for g in d)
    row=summary.setdefault((series,version,path),[0,0,0,None])
    unseen="—"
    if mode=="native":
        row[0]+=len(t)
        row[1]+=late
        row[2]=max(row[2],max(d))
    else:
        unseen=len(output(r)[2])
        row[3]=unseen
    print(f"| {series} | {version} | {path} | {mode} | {host['before']}/{host['after']} | {len(t)} | {sorted(d)[int(.95*len(d))]:.2f} | {max(d):.2f} | {late} | {events} | {stages.count('fallback')} | {unseen} |")

print("""
| Series | Version | Clock | Native calls | Native late | Peak ms | Separate marked unseen |
| --- | --- | --- | ---: | ---: | ---: | ---: |""")
for (series,version,path),(n,late,peak,missing) in summary.items():
    assert n>0 and missing is not None
    print(f"| {series} | {version} | {path} | {n} | {late} | {peak:.2f} | {missing} |")

print("""
## Release default outliers

The default path is unchanged. The earlier total of 35 cannot be compared directly to a run with different host load. In this session the old default produced 11 late intervals, the new default eight and the new event path 22. Event delivery remains optional. These runs do not establish zero stalls.

| Pass | ID | Phase ms | Interval ms |
| ---: | ---: | ---: | ---: |""")
for pass_id in [1,2]:
    r=runs[f"ship322-new{pass_id}.native"]
    for i,dt in enumerate(gaps(r),2):
        if dt>12.5:
            phase=r["ticks"][i-1][2]%5937500/10000
            print(f"| {pass_id} | {i} | {phase:.3f} | {dt:.3f} |")

print("""
All eight late intervals fell in the 100–120 ms phase band. The separate marked pass missed these four IDs.

| ID | Callback to paint ms | Next paint ms | Late callback |
| ---: | ---: | ---: | --- |""")
r=runs["ship322-new1.marked"]
p,reader,ids=output(r)
assert ids==[406,482,619,1332]
for k in ids:
    q=r["ticks"][k-1][2]
    print(f"| {k} | {(p[k]-q)/10000:.3f} | {(p[k+1]-p[k])/10000:.3f} | {'yes' if gaps(r)[k-2]>12.5 else 'no'} |")
print("""
## The 35 earlier intervals

The archived [0.3.21 release captures](WAKE.md) are replayed unchanged. Each row uses the first event of each kind in the interval. Times are milliseconds. Return and wake are offsets from the preceding callback and can overlap. Posting includes time off CPU. Retrieval measures the gap from the post return to dequeue. A negative value means the receiver ran before the posting thread recorded its return. A merged tick is another clock signal while a request is pending. Phase is computed on the original boot's 10 MHz counter.

| Pass | ID | Phase | Interval | Return | Wake | Posting | Retrieval | Merged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |""")
counts=[0]*6
for pass_id in [1,2]:
    r=prior[f"ship321-new{pass_id}.native"]
    for i,dt in enumerate(gaps(r),2):
        if dt<=12.5:
            continue
        a,b=[t[2] for t in r["ticks"][i-2:i]]
        first={}
        for q,s in r["events"]:
            if a<q<=b:
                first.setdefault(s,(q-a)/10000)
        phase=b%5937500/10000
        post=first["posted"]-first["post"]
        queue=first["dequeue"]-first["posted"]
        merged="merged" in first
        for j,flag in enumerate([True,100<=phase<120,post>=2,queue>=2,merged,first["returned"]>1000/120]):
            counts[j]+=int(flag)
        print(f"| {pass_id} | {i} | {phase:.2f} | {dt:.3f} | {first['returned']:.3f} | {first['wake']:.3f} | {post:.3f} | {queue:.3f} | {int(merged)} |")
assert counts[0]==35
print(f"""
Of 35 intervals, {counts[1]} fell inside the original 100–120 ms phase band of the 593.75 ms period. Posting took at least 2 ms in {counts[2]} intervals and retrieval took at least 2 ms in {counts[3]}. A second signal merged in {counts[4]}. Only {counts[5]} had a previous draw return later than one refresh. These categories overlap. This separates observed delays without assigning a unique system cause.

## The 11 earlier missing markers

Each ID reached the paint probe. The last column is the accumulated update count of the first observed successor. The output gap spans the last earlier and first later observed IDs. Neither a missing ID nor the paint timestamp establishes physical scanout.

| ID | Phase ms | Callback to paint ms | Next paint ms | Output gap ms | Accumulated |
| ---: | ---: | ---: | ---: | ---: | ---: |""")
r=prior["ship321-new1.marked"]
p,reader,ids=output(r)
assert ids==[14,370,480,498,754,938,1196,1220,1291,1302,1309]
for k in ids:
    q=r["ticks"][k-1][2]
    prev=next(t for t,n,i in reversed(reader) if i<k)
    after,n,_=next(row for row in reader if row[2]>k)
    print(f"| {k} | {q%5937500/10000:.3f} | {(p[k]-q)/10000:.3f} | {(p[k+1]-p[k])/10000:.3f} | {(after-prev)/10000:.3f} | {n} |")
assert json.loads((root / "examples/frame-sample.json").read_text())==[t[1] for t in prior["ship321-new1.native"]["ticks"]]
print("""
IDs 14 and 754 were followed by samples containing two accumulated updates. Five IDs were followed by another paint in under half a refresh. The preview uses the first archived native pass. Run `python -X utf8 scripts/pacing-clock-report.py` from the repository root to verify the tables.""")
