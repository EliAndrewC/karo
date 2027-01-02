# Finds, for each kept look, promotion's compile minutes and its changes with Rust, parted by whether a promotion with a problem was met.
import json,subprocess,glob
from datetime import datetime
from pathlib import Path
C=Path(subprocess.run(["git","rev-parse","--path-format=absolute","--git-common-dir"],capture_output=True,text=True).stdout.strip())
def s(u): return datetime.fromisoformat(u.replace("Z","+00:00")).timestamp()
looks=[json.loads(l) for l in open(C/"karo-lane/pace.jsonl")]
looks=[v for v in looks if v.get("utc") and v.get("promotion") and v.get("utc")>"2026-12-27T18"]
ran={};moves=[]
for l in open(C/"karo-lane/lane.jsonl",errors="replace"):
    if '"check-' not in l: continue
    v=json.loads(l); o=v.get("id") or v.get("batch") or ""
    if v["event"]=="snapshot" and o.startswith("check-"): ran.setdefault(o,dict(id=o,f=s(v["utc"]),t=None,bad=False,snap=v["snapshot"]))
    elif o in ran:
        p=ran[o]
        if v["event"] in("moved","promoted"): p["t"]=s(v["utc"])
        if v["event"]=="moved": moves.append((s(v["utc"]),v,o))
        p["bad"]|=(v["event"]=="move" and v.get("move")=="dispatch") or v["event"]=="run" and (v.get("code",0)!=0 or bool(v.get("repair")))
ran_of=dict(ran)
ran=sorted(ran.values(),key=lambda p:p["f"])
for i,p in enumerate(ran): p["end"]=p["t"] or (ran[i+1]["f"] if i+1<len(ran) else 9e99)
bad=[(p["f"],p["end"]) for p in ran if p["bad"]]
builds=[]
for f in glob.glob(str(C/"karo-events/*.jsonl")):
    for l in open(f,errors="replace"):
        if '"check-tier"' in l and '"build"' in l:
            try: v=json.loads(l)
            except: continue
            if v.get("make")=="check-tier" and v.get("step")=="build" and v.get("src")=="rust": builds.append((s(v["t0"]),s(v["t1"])))
builds=sorted(set(builds))
print(len(builds),"builds",len(bad),"bad of",len(ran))
# changes from git: first-parent commits of each move
lg=subprocess.run(["git","-C",".","log","--first-parent","--diff-merges=first-parent","--since=2026-12-26","--format=%x01%H %ct %s","--name-only","staging"],capture_output=True,text=True).stdout
ch=[]
for b in lg.split("\x01")[1:]:
    h,*fs=b.strip().split("\n"); H,ct,sub=h.split(" ",2); fs=[x for x in fs if x]
    if sub.startswith(("take develop: ","file-staged: develop's ","staging linked to develop ")): continue
    if any(f.startswith("rust/") and f.endswith((".rs",".toml")) for f in fs): ch.append((H,float(ct)))
order={H:i for i,H in enumerate(subprocess.run(["git","-C",".","log","--first-parent","--format=%H","--since=2026-12-20","staging"],capture_output=True,text=True).stdout.split())}
mv=[]
for t,v,o in moves:
    e=v.get("ran") or (v.get("to") if v.get("prefix") is not None else None) or v.get("snapshot")
    # a repair's own commit is not of staging's line: it carried what its promotion's snapshot held
    if e not in order: e=ran_of[o]["snap"]
    if e in order: mv.append((t,order[e],o))
R={p["id"]:p for p in ran}
import statistics as st
allr=[(ct,next((t for t,e,o in mv if e<=order[H]),9e99)) for H,ct in ch]
inb=lambda a:any(x<=a<y for x,y in bad)
Cc=[];Pp=[];rows=[]
print("until\told\tno_problem\tminutes\tchanges\tproblem\tminutes\tchanges")
prev=None
for v in looks:
    u=s(v["utc"]); since=s(v["since"]) if v.get("since") else prev; prev=u
    if since is None: continue
    B=[(a,b) for a,b in builds if since<=a<u]
    mb=sum(b-a for a,b in B if inb(a))/60; mc=sum(b-a for a,b in B)/60-mb
    nc=sum(1 for ct,t in allr if since<=t<u and not any(x<t<=y for x,y in bad))
    np=sum(1 for ct,t in allr if t>=since and ct<u and any(x<min(t,u) and max(ct,since)<y for x,y in bad))
    o=v["promotion"].get("compile-min-a-change"); f=lambda a,b:round(a/b,1) if b else "-"
    print(v["utc"],round(o,1) if o is not None else "-",f(mc,nc),round(mc),nc,f(mb,np),round(mb),np,sep="\t"); rows.append((mc,nc,mb,np))
print("sum",sum(r[0] for r in rows)/sum(r[1] for r in rows),sum(r[2] for r in rows)/sum(r[3] for r in rows))
print("under5 clean",sum(0<r[1]<5 for r in rows),"none",sum(r[1]==0 for r in rows),"problem",sum(0<r[3]<5 for r in rows),sum(r[3]==0 for r in rows), "min with none", sum(r[0] for r in rows if not r[1]),sum(r[2] for r in rows if not r[3]))
k=[sum(1 for ct,t in allr if ct<x and t>x) for x,y in bad if x>s("2026-12-27T18:00:00Z")]
print("changes with Rust in a red snapshot",len(k),st.median(k),sum(k)/len(k))
g=[sum(1 for ct,t in allr if t==p["t"]) for p in ran if not p["bad"] and p["f"]>s("2026-12-27T18:00:00Z")]
print("in a clean",len(g),sum(g)/len(g))
red=[p for p in ran if p["bad"] and p["f"]>s("2026-12-27T18:00:00Z")]
print("red ones",len(red),"that reached develop",sum(p["t"] is not None for p in red))
