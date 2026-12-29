# Run: python3 -I split.py <ISO UTC> [<ISO UTC to end before>]
# tails of fix builders by whether the last hand-in went through, and what its extra turns did
import collections, glob, json, os, re, sys
since,until=sys.argv[1],(sys.argv[2:]+["9"])[0]
G=collections.defaultdict(list); why=collections.Counter(); ex=collections.defaultdict(list)
for path in sorted(glob.glob(os.path.expanduser("~/.claude/projects/-*--worktrees-b*/*.jsonl"))):
    turns=[];first=start=None;said={}
    for line in open(path,errors="replace"):
        try: r=json.loads(line)
        except ValueError: continue
        if r.get("type") not in("user","assistant") or not r.get("timestamp"): continue
        c=(r.get("message")or{}).get("content")
        if r["type"]=="user" and first is None: first=json.dumps(c); start=r["timestamp"]
        if r["type"]=="assistant":
            i=r["message"]["id"]
            if not turns or turns[-1][0]!=i: turns.append((i,[]))
            turns[-1][1].extend(b for b in c if b.get("type")=="tool_use")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_result": said[b["tool_use_id"]]=json.dumps(b.get("content"))
    m=re.search(r"BUILDER-BRIEF \S+ ([ST]\d+[a-z]?)\S* KIND=fix\b",first or "")
    if not m or not since<=start<until or len(turns)<15: continue
    cmd=lambda b:b["input"].get("command","")
    ins=[i for i,t in enumerate(turns) if any("make builder-done" in cmd(b) for b in t[1])]
    if not ins: G["none"].append(0); continue
    n=len(turns)-ins[-1]
    res=" ".join(said.get(b["id"],"") for b in turns[ins[-1]][1])
    through=bool(re.search(r"committed as|committed there|staging moved",res)) 
    k="through" if through else ("tail<=5 unproved" if n<=5 else "not through")
    G[k].append(n)
    if n>2 and k!="not through":
        later=" ".join(json.dumps(b["input"]) for t in turns[ins[-1]+1:] for b in t[1])
        w=("dispatch-dropped" if "dispatch-dropped" in later else "writes the text whole" if "STATE:" in later and "<<" in later or '"content"' in later else "edits the report" if re.search(r"sed -i|replace\(",later) else "looks at the report" if re.search("(l7r|karo)-reports",later) else "other")
        why[w]+=n-2; ex[w].append(m[1])
    if k=="tail<=5 unproved" : print(m[1],n,res[-160:])
al=[n for v in G.values() for n in v]
print("all",len(al),sum(al)/len(al))
for k,v in G.items(): print(k,len(v),round(sum(v)/len(v),2),"turns past 2:",sum(max(0,x-2) for x in v))
print(why); print(dict(ex))
