# Compares the ways of taking the load out of three readings of a test: each way's time over the time the list holds.
import csv,sys,statistics as s
T={}
for f in sys.argv[1:]:
    for r in csv.DictReader(open(f),delimiter='\t'):
        if r['cpu_after'] is None: continue
        T.setdefault((f,r['test']),[]).append({k:float(v) for k,v in r.items() if k!='test'})
T={k:v for k,v in T.items() if len(v)==3}
R=[r for v in T.values() for r in v]
W=lambda r:max(r['clock_before']/r['cpu_before'],r['clock_after']/r['cpu_after'])
q=lambda a:[round(x,2) for x in s.quantiles(a,n=4)]
print(len(T),'tests; reads',len(R),'| clock ratio over 3:',sum(max(r['clock_before'],r['clock_after'])>3 for r in R),'| wait quarters',q([W(r) for r in R]),'over 3:',sum(W(r)>3 for r in R),'| tests with no reading of wait<=3:',sum(all(W(r)>3 for r in v) for v in T.values()),'| one or two such:',sum(0<sum(W(r)<=3 for r in v)<3 for v in T.values()))
loop={'larger':lambda a,b:max(a,b),'mean':lambda a,b:(a+b)/2,'smaller':lambda a,b:min(a,b)}
pick={'least':min,'middle':s.median}
for floor in (0,1):
  for l,g in loop.items():
    for p,h in pick.items():
      out=[]
      for v in T.values():
        ok=[r for r in v if W(r)<=3]
        if not ok: continue
        c=[]
        for r in ok:
            x=r['read_ms']/g(r['clock_before'],r['clock_after'])
            if floor: x=max(x,min(r['read_ms'],max(0,r['cpu_ms']/min(r['cpu_before'],r['cpu_after'])-20)))
            c.append(x)
        out.append((h(c),v[0]['listed_ms']))
      z=[a/b for a,b in out]
      print(f'floor {floor} loop {l:7} {p:6} median {s.median(z):.2f} quarters {q(z)} range {min(z):.2f}-{max(z):.2f} under 10 ms {sum(a<10 for a,b in out)} within 2x {sum(.5<=x<=2 for x in z)} of {len(z)}')
