# How many more crates each promotion since a date tests if the crates whose tests drive the gate whole are tested whenever one they build on changed: python3 -I flows.py <from utc> [<crate> ...]
import json,sys,re,os,collections,statistics as st
sys.path.insert(0,os.environ["PICKS"])  # the folder of 2026-12-27/s2092-further, its callers.py reading /karo/.git
import further
from further import World,pick,g
FLOWS=['rust/gate/crates/'+x for x in (sys.argv[2:] or ['land_carry','land_run','lane_flow'])]
rows=[json.loads(l) for l in open('/karo/.git/karo-lane/lane.jsonl')]
seen=set(); more=[]; fired=collections.Counter(); own_c=[]; n=0; days=set(); total=0
for r in rows:
    if r['utc']<sys.argv[1] or r.get('event')!='snapshot' or not r.get('snapshot'): continue
    s=r['snapshot']; b=r.get('develop') or r.get('base')
    if not b or s in seen: continue
    seen.add(s); total+=1
    base=g('merge-base',b,s).decode().strip()
    if not base: continue
    files=[f for f in g('diff','--name-only','--no-renames',base,s,'--','rust').decode().split('\n') if f]
    names=[x for x in g('ls-tree','-r','--name-only',s,'rust').decode().split('\n') if x.endswith('/Cargo.toml') and x!='rust/Cargo.toml']
    crates={x[:-11] for x in names}
    def owner(p):
        o=[c for c in crates if p.startswith(c+'/')]; return max(o,key=len) if o else None
    code=[f for f in files if f.endswith('.rs') and '/src/' in f and not further.is_tests(f)]
    changed={owner(f) for f in code}-{None}; own={owner(f) for f in files if f.endswith('.rs') or f.endswith('.toml')}-{None}
    deps={}
    def direct(c):
        if c not in deps:
            t=g('show',f'{s}:{c}/Cargo.toml').decode(); t=re.split(r'\[dev-dependencies\]',t)[0] if False else t
            deps[c]={os.path.normpath(c+'/'+p) for p in re.findall(r'path\s*=\s*"([^"]+)"',t)}&crates
        return deps[c]
    k=0
    for f in FLOWS:
        if f not in crates or f in own: continue
        up=set();q=[f]
        while q:
            for d in direct(q.pop()):
                if d not in up: up.add(d);q.append(d)
        if up&changed: k+=1; fired[f]+=1
    more.append(k); n+=1; days.add(r['utc'][:10])
print('snapshots',total,'read',n,'days',len(days),'crates more: median',st.median(more),'mean',round(st.mean(more),2),'most',max(more),dict(fired),'none in',more.count(0))
