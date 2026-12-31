# Finds the promotions in which a crate that names what the change altered was tested by its tree readers alone: the crates of each log line "only files its tests read moved", set against the pick of changed/callers.rs (modelled)
import sys,re,json,glob,os
sys.path.insert(0,sys.argv[2])  # the folder of 2026-12-27/s2092-further, its callers.py reading /karo/.git
import further
from further import World,tree,g,items,is_tests,module,hits,clean
import collections
rows=[json.loads(l) for l in open('/karo/.git/karo-lane/lane.jsonl')]
seen=set();n=0;hit=0;tot=0;names=collections.Counter()
for r in rows:
    if r['utc']<sys.argv[1] or r.get('event')!='snapshot' or r['snapshot'] in seen: continue
    seen.add(r['snapshot'])
    log=f"/karo/.git/karo-lane/attempts/{r['id']}.log"
    if not os.path.exists(log): continue
    t=open(log,errors='replace').read()
    rd=set(re.findall(r'test on (\S+): only files its tests read moved',t)); 
    n+=1
    if not rd: continue
    s=r['snapshot'];b=g('merge-base',r['develop'],s).decode().strip()
    d=[f for f in g('diff','--name-only','--no-renames',b,s,'--','rust').decode().split('\n') if f.endswith('.rs') and '/src/' in f and not is_tests(f)]
    if not d: continue
    W=World(s);B=tree(b);T=collections.defaultdict(list)
    for f in d:
        if f not in B: continue
        new=items(W.T.get(f,''),False)
        for (nm,ty),v in items(B[f],False).items():
            w=new.get((nm,ty))
            if w and w[2:]==v[2:]: continue
            T[nm].append((W.owner(f) or '',module(f),ty,w is None or w[2]!=v[2],f))
    got=[c for c in rd if c in W.crates and any(hits(clean(x),x,f,c,T,W) for f,x in W.src[c])]
    if got: hit+=1;tot+=len(got);names.update(got);print(r['utc'],r['id'],[x.split('/')[-1] for x in got],flush=True)
print('promotions',n,'with such a crate',hit,'crates',tot,dict(names))
