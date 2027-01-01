# Finds how the time of promotion's suite runs grows with the number of suites, the wait for a processor taken out
# suites.py: run in the clone
import json,glob,subprocess,collections,math,bisect
from datetime import datetime
at=lambda s: datetime.fromisoformat(s.replace("Z","+00:00")).timestamp()
sam=[]
for p in glob.glob('.git/karo-events/samples/mem-samples*.jsonl'):
    for l in open(p):
        try: r=json.loads(l); sam.append((at(r['utc']),r['own']['cpu_some'][1]))
        except (ValueError,KeyError,TypeError): pass
sam.sort(); T=[t for t,_ in sam]; print('samples',len(sam))
o=subprocess.run(['grep','-hE','"make":"(check-tier|hooks-test|hooks-changed)"',*glob.glob('.git/karo-events/*.jsonl')],capture_output=True,text=True).stdout
W=[];S=collections.defaultdict(list)
for l in o.splitlines():
    try:r=json.loads(l)
    except ValueError: continue
    if r.get('ev')!='Phase': continue
    if r['step']=='run' and r.get('code')==0: W.append(r)
    if r['step']=='suite': S[r['make'],str(r.get('run'))].append(r)
V=[]
for w in W:
    a,b=at(w['t0']),at(w['t1'])
    x={r['name'] for r in S[w['make'],str(w.get('run'))] if at(r['t0'])>=a-1 and at(r['t1'])<=b+1}
    i,j=bisect.bisect_left(T,a-60),bisect.bisect_right(T,b+60)
    if x and j>i:
        m=1+sum(c for _,c in sam[i:j])/(j-i)/12
        V.append((len(x),(b-a)/m,m))
q=lambda v,p: sorted(v)[max(0,math.ceil(len(v)*p)-1)]
B=((4,7),(8,15),(16,40),(41,70),(71,200))
for cap in(1.5,2.24,99):
    v=[x for x in V if x[2]<=cap]; print('slowdown to',cap,'runs',len(v))
    pts=collections.defaultdict(list)
    for a,b in((1,1),(2,3))+B:
        y=[x for x in v if a<=x[0]<=b]
        if not y: continue
        n=sum(x[0] for x in y)/len(y); z=[round(q([x[1] for x in y],p)) for p in(.5,.75,.9,1)]
        print('  ',a,b,len(y),round(n,1),z)
        if a>=4:
            for k,p in enumerate((.5,.75,.9)): pts[p].append((math.log(n),math.log(z[k]),len(y)**.5))
    for p,P in pts.items():
        w=sum(c for *_,c in P); mx=sum(a*c for a,_,c in P)/w; my=sum(b*c for _,b,c in P)/w
        d=sum(c*(a-mx)**2 for a,_,c in P)
        if d: print('   power at',p,round(sum(c*(a-mx)*(b-my) for a,b,c in P)/d,2))
