# Compares ways of taking the start of the program off the processor floor, on the raw terms of a list run.
import sys,statistics as s
T={}
for l in open(sys.argv[1]):
    if l.startswith('RAW\t'):
        f=l.rstrip().split('\t'); T.setdefault(f[1],[]).append([float(x) for x in f[2:]])
old={c[1]:float(c[2]) for c in (l.rstrip('\n').split('\t') for l in open(sys.argv[2])) if len(c)==6 and c[0].endswith('land_carry')}
print('tests',len(T),'readings',sum(map(len,T.values())),'slower median',s.median(min(r[4],r[5]) for v in T.values() for r in v))
# what the start takes at full speed: all the run's processor time less what the test can have used at most, its clock time
ex=sorted((r[1]-r[0])/min(r[4],r[5])*1000 for v in T.values() for r in v)
print('processor over clock, at full speed, ms: quarters',[round(x,1) for x in s.quantiles(ex,n=4)],'p90',round(ex[int(.9*len(ex))],1),'most',round(ex[-1],1))
def way(start,after,loop=min):
    out={}
    for t,v in T.items():
        c=[]
        for sec,used,ra,rb,sa,sb in v:
            sl=loop(sa,sb); fl=(used/sl-start) if after else (used-start)/sl
            c.append(1000*max(sec/max(ra,rb),min(sec,max(0,fl))))
        out[t]=min(c)
    z=[out[t]/old[t] for t in old if t in out]; k=sum(out[t]>=10 for t in out if t not in old)
    return f'known {len(z)} median {s.median(z):.2f} quarters {[round(x,2) for x in s.quantiles(z,n=4)]} known under 10 ms {sum(out[t]<10 for t in old if t in out)} | others at 10 ms or more {k} of {len(out)-len(z)}'
print('no floor            ',way(1e9,True))
print('20 ms, then divided ',way(.02,False))
for st in (.01,.015,.02,.025,.03): print(f'divided, then {st*1000:.0f} ms',way(st,True))
