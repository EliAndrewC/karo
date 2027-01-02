# sorts the minutes said to run beside other work by what the session was doing meanwhile
import json,glob,os,collections as C,sys
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
BU={'build','check','cover-build','lint','tool-build'}
for a,b in (('2026-12-28T10:00:00Z','2026-12-28T15:00:00Z'),('2026-12-28T18:20:00Z','2026-12-28T19:36:00Z')):
  lo,hi=P(a),P(b);B={};calls=C.defaultdict(list);op={};bg={};W=[]
  for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    if os.path.getmtime(f)<lo: continue
    for l in open(f,errors='ignore'):
      if '2026-12-28T' not in l: continue
      if 'ToolUse' in l and '"Bash"' in l:
        d=json.loads(l)
        if d['ev']=='PreToolUse': op[d['id']]=(P(d['t']),d['sid'],d.get('make',''))
        elif d['ev'].startswith('Post') and d['id'] in op:
          t,s,m=op.pop(d['id']); calls[s].append((t,P(d['t']),m,bool(d.get('bg'))))
          if d.get('bg'): bg[d['id']]=len(calls[s])-1,s
      elif '"BgEnd"' in l:
        d=json.loads(l)
        if d.get('id') in bg:
          i,s=bg[d['id']]; c=calls[s][i]; calls[s].append((c[0],P(d['t']),c[2],'end'))
      elif '"Phase"' in l and '/.worktrees/b' in l:
        d=json.loads(l)
        x,y=P(d['t0']),P(d['t1'])
        if d['step'] in BU and lo<=x<hi: B[(x,y,d['step'],d['clone'])]=(d.get('sid'),d.get('make',''))
        if d['step']=='slot-wait': W.append((x,y,d['clone']))
  T=C.Counter();n=0
  for (x,y,st,cl),(s,m) in B.items():
    if y-x<1: continue
    cs=[c for c in calls[s] if c[1]>x and c[0]<y]
    ev=sorted({x,y}|{t for c in cs for t in c[:2] if x<t<y}|{t for w in W if w[2]==cl for t in w[:2] if x<t<y})
    for u,v in zip(ev,ev[1:]):
      if any(w[2]==cl and w[0]<=u and w[1]>=v for w in W): continue
      o=[c for c in cs if c[0]<=u and c[1]>=v]
      fg=[c for c in o if c[3]!='end']
      if any(c[2]==m for c in fg): k='call of its make'
      elif any(not c[2] and c[0]<=x+.1 for c in fg): k='no make, open at its start'
      elif any(not c[2] and c[1]-c[0]>=10 for c in fg): k='no make, 10 s or more'
      elif any(not c[2] for c in fg): k='no make, shorter'
      elif fg: k='another make, open at its start' if any(c[0]<=x+.1 for c in fg) else 'another make, later: '+'/'.join(sorted({c[2] for c in fg}))[:40]
      else:
        nxt=min([c[0] for c in calls[s] if c[0]>=v],default=None); prv=max([c[1] for c in calls[s] if c[3]!='end' and c[1]<=u],default=None)
        g=(nxt or 1e12)-(prv or 0)
        k=('in a background call' if any(c[3]=='end' and c[2]==m for c in o) else 'no call')+(', gap over 60 s' if g>60 else ', gap shorter')
      T[k]+=(v-u)*60/(hi-lo)
  print(a); [print(round(v,1),k) for k,v in T.most_common(16)]
