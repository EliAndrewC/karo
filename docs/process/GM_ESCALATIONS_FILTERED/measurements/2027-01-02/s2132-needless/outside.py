# how many seconds the pool's trees spent compiling outside crates made before, by three ways of calling two compiles alike, and whether their lines hold a text
import json,glob,sys
from datetime import datetime,timedelta
P=lambda s: datetime.fromisoformat(s.replace('Z','+00:00'))
end=P(sys.argv[1]); since=end-timedelta(hours=float(sys.argv[2])); back=since-timedelta(hours=24)
rows=[]
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
  for s in open(f,errors='replace'):
    if '"units"' not in s: continue
    try: l=json.loads(s)
    except ValueError: continue
    if l.get('step')!='build': continue
    t=l['t1']
    rows.append((l,t))

rows=[(P(t) if isinstance(t,str) else datetime.fromtimestamp(t,end.tzinfo),l) for l,t in rows]
rows=sorted((r for r in rows if back<=r[0]<end),key=lambda r:r[0])
seen=[set(),set(),set()]; tot=[0]*5; n=[0]*5; hashes={}; why={}; new={}
for t,l in rows:
  keys=[]
  for u in l['units']:
    name=u['crate']
    if name.startswith(('karo','l7r')) or u.get('content') : 
      if not name.startswith(('karo','l7r')): tot[4]+=u.get('secs') or 0;n[4]+=1; new[name+' (has content)']=1
      continue
    if u.get('served') or not u.get('secs'): continue
    k=(u.get('unit'),(name,u['kind'],u['profile'],tuple(u['features'])),(name,u['kind']))
    hashes.setdefault(k[1],set()).add(k[0])
    if t>=since:
      tot[3]+=u['secs'];n[3]+=1
      for i in range(3):
        if k[i] in seen[i]: tot[i]+=u['secs'];n[i]+=1
      if k[1] not in seen[1]: new[str(k[1][:3])]=new.get(str(k[1][:3]),0)+u['secs']
      w=(u.get('why') or 'none')[:60]; why[w]=why.get(w,0)+u['secs']
    keys.append(k)
  for k in keys:
    for i in range(3): seen[i].add(k[i])
print('min, count: same unit hash, same crate kind profile features, same crate kind, all, has a text'); print([(round(a/60,1),b) for a,b in zip(tot,n)])
print('alike kinds with more than one hash:',sum(len(v)>1 for v in hashes.values()),'of',len(hashes))
print(sorted(why.items(),key=lambda x:-x[1])[:8]); print(sorted(new.items(),key=lambda x:-x[1])[:12])
