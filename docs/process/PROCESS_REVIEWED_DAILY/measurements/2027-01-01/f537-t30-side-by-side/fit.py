# Finds the power of the crates by which the time of runs of several crates grows, by step and over all, at the median and at the slowest tenth
# fit.py <runs.tsv>: a line a run, its day, step, seconds, slowdown by the load, red, processor seconds, amounts, id and end, as results.md says; run in the repository
import collections,json,sys,math
S='.settings/'
est={e['step']:e for e in json.load(open(S+'step-estimates.json'))}
tops=dict(json.load(open(S+'step-times.json'))['sizes'])
A=json.load(open(S+'step-times.json'))['events']['amounts']
import fnmatch
q=lambda v,p: sorted(v)[max(0,math.ceil(len(v)*p)-1)]
def load(cap,lo):
    R=collections.defaultdict(list)
    for l in open(sys.argv[1]):
        f=l.rstrip('\n').split('\t')
        if len(f)!=9: continue
        d,st,s,met,red,cpu,of,i,to=f
        met=float(met)
        if red=='true' or met<0 or met>cap or st not in est or 'crate' not in est[st]['per']: continue
        of=dict((w.rsplit('=',1)[0],float(w.rsplit('=',1)[1])) for w in of.split(';') if w)
        n=of.get('a crate')
        if n and n>=lo: R[st].append((n,float(s)/met,cpu))
    return R
def slope(pts):
    W=sum(w for *_,w in pts); mx=sum(x*w for x,_,w in pts)/W; my=sum(y*w for _,y,w in pts)/W
    d=sum(w*(x-mx)**2 for x,_,w in pts)
    return sum(w*(x-mx)*(y-my) for x,y,w in pts)/d if d else float('nan')
B=[(1,2),(3,5),(6,10),(11,20),(21,40),(41,70),(71,999)]
for cap in (1.3,2.24):
  R=load(cap,3)
  print('slowdown to',cap)
  al=[]
  for st,v in sorted(R.items()):
    out=[]
    for p in (.5,.75,.9):
        pts=[]
        for a,b in B:
            x=[(n,s) for n,s,_ in v if a<=n<=b]
            if len(x)>=10: pts.append((math.log(sum(n for n,_ in x)/len(x)),math.log(max(q([s for _,s in x],p),.01)),len(x)**.5))
        out.append(round(slope(pts),2) if len(pts)>2 else None)
    if any(o is not None for o in out): print('  ',st,len(v),out)
# limits against runs: how many past by grows
R=load(2.24,1)
amt={st:next((h for w,(f,h) in A.items() if fnmatch.fnmatchcase(est[st]['per'],w)),1) for st in R}
for g in (1,.75,.6,.5,.4,.33,0):
    r=[]
    for a,b in B:
        n=o=0
        for st,v in R.items():
            for c,s,_ in v:
                if a<=c<=b:
                    n+=1; o+= s>tops[est[st]['size']]*max(c/amt[st],1)**g
        r.append(f'{o/n:.3f}' if n else '-')
    print('grows',g,'share past the limit by crates',list(zip([b[0] for b in B],r)))
