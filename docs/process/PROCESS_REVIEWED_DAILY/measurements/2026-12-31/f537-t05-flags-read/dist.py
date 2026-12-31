# Prints how long each step's runs took, three days together, and where the slow ones' time went
import json,collections,datetime
P=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
g=collections.defaultdict(list)
for l in open('/tmp/537-t05-lines.jsonl'):
    d=json.loads(l); g[f"{d.get('make') or d.get('src')}:{d['step']}"].append((d.get('secs') if isinstance(d.get('secs'),(int,float)) else P(d['t1'])-P(d['t0']),d))
for k,v in sorted(g.items()):
    s=sorted(x for x,_ in v); q=lambda p:round(s[min(len(s)-1,int(p*len(s)))],2)
    b=[sum(1 for x in s if lo<=x<hi) for lo,hi in ((0,.1),(.1,.7),(.7,2),(2,10),(10,60),(60,600),(600,1e9))]
    c=collections.Counter(str(len(d.get('units') or [])) if 'units' in d else '-' for x,d in v)
    nob=[x for x,d in v if not d.get('units')]; wi=[x for x,d in v if d.get('units')]
    m=lambda a:round(sorted(a)[len(a)//2],2) if a else None
    print(k,'n',len(s),'q10/50/90/99',q(.1),q(.5),q(.9),q(.99),'by size',b,'| compiled something:',len(wi),'median',m(wi),'| nothing:',len(nob),'median',m(nob))
