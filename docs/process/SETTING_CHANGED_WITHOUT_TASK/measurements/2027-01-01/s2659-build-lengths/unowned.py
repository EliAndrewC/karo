# finds which waits for a first place no build holds, and what the by-hand count held besides
import json,glob,os,collections as C
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
lo,hi=P('2026-12-28T10:00:00Z'),P('2026-12-28T15:00:00Z')
W=[];B=C.defaultdict(list);H=C.Counter();seen=set()
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
  if os.path.getmtime(f)<lo: continue
  for l in open(f,errors='ignore'):
    if '"Phase"' not in l or '2026-12-28T' not in l: continue
    try:d=json.loads(l)
    except:continue
    if '/.worktrees/b' not in d.get('clone',''):continue
    a,b=P(d['t0']),P(d['t1'])
    if b<lo or a>=hi: continue
    k=(d['step'],a,b,d['clone'])
    if k in seen: continue
    seen.add(k)
    if d['step']=='slot-wait': W.append((a,b,d))
    else: B[d['clone']].append((a,b,d))
    if lo<=a<hi: H[d['step']]+=(b-a)/60/5
print([x for x in H.most_common(14)])
U=C.Counter();E={}
for a,b,d in W:
  if any(x<=a+.05 and y+.05>=b and e['step'] in('build','check','cover-build','lint','tool-build') and e.get('make')==d.get('make') for x,y,e in B[d['clone']]): continue
  near=[e['step'] for x,y,e in B[d['clone']] if x<=a+.05 and y+.05>=b and e.get('run')==d.get('run')]
  after=sorted((x-b,e['step'],e.get('run')==d.get('run')) for x,y,e in B[d['clone']] if x>=b-1)[:1]
  k=(d['make'],d.get('line'),d.get('code'),bool(d.get('wide')),tuple(sorted(set(near))),after[0][1] if after else None); U[k]+=(b-a)/60/5
for k,v in U.most_common(15): print(round(v,1),k)
