# finds, for each hand-in on staging of 2026-12-31, whether its spec changes only close tasks (the kept ranking may stand) or change others
import json,subprocess,re,collections
g=lambda *a: subprocess.run(['git',*a],capture_output=True,text=True).stdout
G=g('rev-parse','--path-format=absolute','--git-common-dir').strip()+'/'
refl=[l.split()[:2]+[int(l.split('>')[1].split()[0])] for l in open(G+'logs/refs/heads/staging')][-1000:]
from datetime import datetime as D
rel=[D.fromisoformat(json.loads(l)['utc'].replace('Z','+00:00')).timestamp() for l in open(G+'builder-pool.log') if '"utc":"2026-12-31T' in l and '"release"' in l]
c=collections.Counter(); ex=[]
for a,b,t in refl:
    if not any(0<=r-t<=2 for r in rel): continue
    out=[l.split('\t') for l in g('diff','--name-status','--no-renames',a,b,'--','specs').splitlines()]
    closed={re.sub(r'.*/','',p) for s,p in out if s=='D' and not '/closed/' in p}
    dirs={p.split('/tasks/')[0] for s,p in out if s=='D' and '/tasks/' in p}
    rest=[(s,p) for s,p in out if re.sub(r'.*/','',p) not in closed and not (p.rsplit('/',1)[1] in('plan.md','plan-done.md') and p.rsplit('/',1)[0] in dirs)]
    if not out: k='no spec'
    elif not rest: k='closes only'
    else: k='others: '+','.join(sorted({s for s,_ in rest})); ex.append((b[:9],rest[:3]))
    c[k]+=1
print(c); [print(e) for e in ex[:14]]
