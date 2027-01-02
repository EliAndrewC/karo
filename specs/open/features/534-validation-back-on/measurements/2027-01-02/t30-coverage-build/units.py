# Sums what the lints and coverage builds of one tree compiled between two times, by the kind of unit, with how often a library was compiled again.
import json,pathlib,sys,collections
tree,a,b=sys.argv[1:4]
for step in ('lint','cover-build'):
  c=collections.Counter();n=collections.Counter();crates=collections.Counter();cpu=rows=code=0
  for p in pathlib.Path('/karo/.git/karo-events').glob('*.jsonl'):
    for l in p.open(errors='replace'):
      if f'"step":"{step}"' not in l: continue
      try:r=json.loads(l)
      except ValueError: continue
      if not r.get('clone','').endswith('/'+tree) or not a<=r.get('t0','')<b: continue
      rows+=1;cpu+=r.get('cpu') or 0
      for u in r.get('units') or []:
        t=u.get('kind','?').split('-')[0]; c[t]+=u.get('secs') or 0; n[t]+=1;n['served']+=bool(u.get('served'))
        if t=='lib' : crates[u['crate']]+=1
  print(step,'rows',rows,'cpu',round(cpu),'units',dict(n),'unit secs',{k:round(v) for k,v in c.items()},'distinct libs',len(crates),'most',crates.most_common(3))
