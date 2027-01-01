# sets the flags and slow runs that the old and new program found over the same days side by side
import json,collections,sys
O,N=sys.argv[1:] # what each program left: <O>.txt of TEXT=1 and <O>.jsonl, the kept days
def flags(p): return {(f['step'],f['flag']):f for f in (json.loads(l[5:]) for l in open(p) if l.startswith('FLAG '))}
def rows(p):
  d=collections.defaultdict(lambda:[0,0.0,0])
  for l in open(p):
    r=json.loads(l)
    if '2026-12-28'<=r['day']<='2026-12-30':
      x=d[r['step']];x[0]+=r['slow'];x[1]+=r['slow_s'];x[2]+=r['runs']
  return d
o,n=flags(O+'.txt'),flags(N+'.txt')
for k in('above','below','slower','tail'):print(k,sum(f[1]==k for f in o),'->',sum(f[1]==k for f in n),'gone',[f[0] for f in o if f[1]==k and f not in n],'new',[f[0] for f in n if f[1]==k and f not in o])
a,b=rows(O+'.jsonl'),rows(N+'.jsonl')
print('28-30 slow runs',sum(x[0] for x in a.values()),'->',sum(x[0] for x in b.values()))
for s in sorted(a,key=lambda s:-a[s][1])[:22]:print(s,a[s][2],'runs; slow',a[s][0],'->',b[s][0] if s in b else '-','; s',round(a[s][1]),'->',round(b[s][1]) if s in b else '-')
print('top now');[print(k,f['loss_s'],f.get('figure'),f.get('figure_for_one'),f.get('should'),f.get('slow')) for k,f in list(n.items())[:14]]
