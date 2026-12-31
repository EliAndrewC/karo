# Counts the slow runs of the ten flags by the rule of make step-times: each run divided by the load of its own minutes, one past the trusted slowdown left out
import json,glob,collections,datetime,math
P=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
lo,hi=P('2026-12-27T00:00:00Z'),P('2026-12-31T00:00:00Z')
m=collections.defaultdict(list)
for f in glob.glob('/karo/.git/karo-events/samples/mem-samples*'):
    for l in open(f,errors='replace'):
        if not l.startswith('{"utc":"2026-12-'): continue
        t=P(l[8:28])
        if not lo<=t<hi: continue
        try:o=json.loads(l)['own']
        except Exception: continue
        m[int(t//60)].append((o.get('cpu_some')or[0,0])[1] or 0)
m={k:sum(v)/len(v) for k,v in m.items()}
W={'check-tier:build':(60,'c'),'builder-checks:build':(60,'c'),'rust:tool-build':(10,'u'),'check-tier:run':(60,'c'),'check-tier:suite':(10,'c')}
g=collections.defaultdict(list)
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l[:600] and '"Phase"' not in l: continue
        if '2026-12-' not in l: continue
        try:d=json.loads(l)
        except Exception: continue
        if d.get('ev')!='Phase' or 't1' not in d: continue
        k=f"{d.get('make') or d.get('src')}:{d.get('step')}"
        day=d['t1'][:10]
        if k in W and '2026-12-28'<=day<='2026-12-30': g[k,day].append(d)
tot=collections.defaultdict(lambda:collections.Counter()); keep=collections.defaultdict(list)
for (k,day),v in sorted(g.items()):
    T=W[k][0]; c=[]
    for d in v:
        a,b=P(d['t0']),P(d['t1']); x=[m[i] for i in range(int(a//60),int(b//60)+1) if i in m]
        if not x: continue
        L=1+sum(x)/len(x)/12
        if L>2.24: continue
        c.append(((d['secs'] if isinstance(d.get('secs'),(int,float)) else b-a)/L,d))
    w=sorted(s for s,d in c if not d.get('code'))
    if not w: continue
    med=w[math.ceil(len(w)/2)-1]
    sl=[(s,d) for s,d in c if s>=10*med]
    t=tot[k]
    for s,d in sl:
        n=max(1,len(d.get('crates') or [])); u=len(d.get('units') or [])
        t['slow']+=1;t['loss']+=s-med;t['in']+=s<=T;t['loss_in']+=(s-med)*(s<=T);t['3x']+=s>=3*T
        t['over']+=max(0,s-T);t['in_per_crate']+=s/n<=T; t['none_compiled']+=u==0;t['over5units']+=u>5;t['red']+=bool(d.get('code'))
        t['loss_over']+=(s-med)*(s>T);t['wide']+=bool(d.get('wide'))
        keep[k].append((s,d))
    print(k,day,'runs',len(v),'median',round(med,3),'slow',len(sl))
for k,t in tot.items(): print(k,{a:round(b) for a,b in t.items()})
print('tool-build slow by wide'); print(collections.Counter(str(d.get('wide'))[:60] for s,d in keep['rust:tool-build']).most_common(8))
print('units', sorted(len(d.get('units') or []) for s,d in keep['rust:tool-build']))
c=collections.defaultdict(list)
for s,d in keep['check-tier:suite']: c[d.get('name')].append((round(s),d.get('code')))
for n,v in sorted(c.items(),key=lambda z:-sum(a for a,_ in z[1])): print(n,len(v),v[:6])
r=sorted(keep['check-tier:run'],key=lambda z:-z[0]); c=collections.Counter((d.get('run')) for s,d in r); print(len(c),c.most_common(12))
for s,d in r[:3]+r[60:63]: print(round(s),{a:b for a,b in d.items() if a not in('units',)})
# builds past size where few crates asked and few compiled
for k in ('check-tier:build','builder-checks:build'):
    z=[(s,d) for s,d in keep[k] if s>60]
    print(k,'past 60:',len(z),'one crate asked',sum(len(d.get('crates')or[])==1 for s,d in z),'unit secs < third of wall',sum(sum(x.get('secs') or 0 for x in d.get('units')or[])<(P(d['t1'])-P(d['t0']))/3 for s,d in z), 'loss share', round(sum(s for s,d in z)/sum(s for s,d in keep[k]),2))
    zz=[(s,d) for s,d in keep[k]]; print('  all slow, wall over 3x unit secs:',sum(sum(x.get('secs') or 0 for x in d.get('units')or[])<(P(d['t1'])-P(d['t0']))/3 for s,d in zz),'their s',round(sum(s for s,d in zz if sum(x.get('secs') or 0 for x in d.get('units')or[])<(P(d['t1'])-P(d['t0']))/3)))
