# For each test just under the bar: its calm time in each pass (the least of three) and how often all three runs were at 10 ms, by the old limit and the new.
import csv,sys
T={}
for f in sys.argv[1:]:
    P={}
    for r in csv.DictReader(open(f),delimiter='\t'): P.setdefault((r['pass'],r['test']),[]).append({k:float(v) for k,v in r.items() if k!='test'})
    for (_,t),v in P.items():
        c=[];o=[];n=[]
        for r in v:
            ratio=max(1,r['clock_before'],r['clock_after']); slower=min(r['cpu_before'],r['cpu_after']); wait=max(1,r['clock_before']/r['cpu_before'],r['clock_after']/r['cpu_after'])
            floor=min(r['read_ms'],max(0,r['cpu_ms']/slower-20)); x=max(r['read_ms']/ratio,floor); c.append(x)
            o.append(floor>=10 or x>=(20 if ratio>3 else 10)); n.append(floor>=10 or x>=(20 if wait>3 else 10))
        T.setdefault(t,[]).append((min(c),all(o),all(n),min(r['read_ms'] for r in v)))
for t,v in T.items(): print(f"{t:24} passes {len(v)} old refused {sum(a[1] for a in v)} new refused {sum(a[2] for a in v)} least read {min(a[3] for a in v):.0f} ms calm", ' '.join(f'{a[0]:.1f}' for a in v))
