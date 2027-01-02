# Replays the queue as built, then with each saving divided by what its task costs, on minutes and tokens side by side (goal.md).
# PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
import random,re,statistics as st
import replay2 as r
T=r.T
# S2451's percents, read by hand from filings older than the %/week field
PCT={'S2544':12.6,'S2546':10.9,'S2548':23.6,'S2550':6.9,'S2552':9.9,'S2554':1.6,'S2555':5.0,'S2556':2.2,'S2609':5.9,'S2601':3.0,'S2589':.6,'S2588':2.0}
for i,x in T.items():
    b=(r.R[i].get('benefit') or '')+' '+(r.R[i].get('now_benefit') or '')
    m=re.search(r'([\d.]+) %/week',b) or re.search(r'\[benefit: [^\]]*?([\d.]+) %/week',r.R[i]['title'] or ''); x['pct']=PCT.get(i) or (float(m[1]) if m else 0.)
    m=re.search(r'([\d.]+) (?:min|turns)/day',b); x['text']=max(x['text'],float(m[1]) if m else 0.)
    x['saves']=x['text']>0 or x['pct']>0 or x['perf'] or 'Token-efficiency' in x['type']
    x['known']=x['cost']
mid=st.median(x['known'] for x in T.values() if x['saves'])
def key(by=None,whole=False):
    def k(x,t):
        kind=400 if x['sev']=='B' else 350 if x['meas'] else 300 if x['saves'] else 200 if x['sev']=='C' else 0 if x['sev']=='D' else 100
        size=20*x['pct']+.1*x['text']; f=mid/max(x[by],1) if by else 1
        # whole: the saving kind's own 300 points are divided too, so that a cheap task of small saving passes a dear one of larger
        s=kind*f+size*f if whole and kind==300 else kind+size*f
        return (0 if x['block'] else 1 if x['gm'] else 2,-s,x['n'])
    return k
def ratio(by):     # the title's own wording: savings among themselves by benefit for effort, those that say no size last
    def k(x,t):
        a,s,n=key()(x,t); kind=x['saves'] and x['sev']!='B' and not x['meas']
        return (a,-300 if kind else s,-(20*x['pct']+.1*x['text'])/max(x[by],1) if kind else 0,n)
    return k
pol={'as built':key(),'size divided, kind cost':key('guess'),'size divided, true cost':key('known'),'points and size divided, kind cost':key('guess',True),
 'points and size divided, true cost':key('known',True),'savings by benefit for effort, kind cost':ratio('guess'),'savings by benefit for effort, true cost':ratio('known')}
W={}
for n,k in pol.items():
    s,f=r.run(k); W[n]=(s,{i:r.F(min(f.get(i,r.T1),r.T1))-r.F(T[i]['f']) for i in T})
week=r.N/((r.sec(r.T1)-r.sec(r.T0))/86400)*7; rn=random.Random(3)
def rng(ids,v,n):
    d=[]
    for _ in range(2000):
        k=rn.choices(ids,k=len(ids)); a=sum(W[n][1][i]*v(i) for i in k); b=sum(W['as built'][1][i]*v(i) for i in k); d.append(100*(a/max(b,1e-9)-1))
    d.sort(); return d[100],d[1900]
mins=[i for i in T if T[i]['text']]; tok=[i for i in T if T[i]['pct']]
print('WINDOW',r.T0,r.T1,'| tasks',len(T),'finished',r.N,'| save',sum(x['saves'] for x in T.values()),'say minutes',len(mins),'say tokens',len(tok),'| middle cost of a saving %.0f min'%mid)
for n,(s,w) in W.items():
    o=[]
    for ids,v in((mins,lambda i:T[i]['text']/r.DAY/r.N*100),(tok,lambda i:T[i]['pct']/week)):
        a=sum(w[i]*v(i) for i in ids); b=sum(W['as built'][1][i]*v(i) for i in ids)
        o.append('%7.2f %+4.0f%% (%+.0f..%+.0f)'%((a,100*(a/max(b,1e-9)-1))+rng(ids,v,n)) if ids else '-')
    q=sorted(r.F(s.get(i,r.T1))-r.F(x['f']) for i,x in T.items() if x['sev']=='B') or [0]
    v=[r.F(s.get(i,r.T1))-r.F(x['f']) for i,x in T.items() if x['saves']]
    print('%-42s minutes %-26s tokens %-26s critical %s, %s savings wait %s, not started %d'%(n,*o,st.median(q),q[-1],st.median(v),sum(x['saves'] and i not in s for i,x in T.items())))
d=[abs(W['as built'][1][i]-W['savings by benefit for effort, true cost'][1][i]) for i in mins+tok]
big=sorted(mins,key=lambda i:-W['as built'][1][i]*T[i]['text'])[:5]
print('the five that lose most minutes as built:',[(i,T[i]['text'],round(T[i]['known']),W['as built'][1][i],W['savings by benefit for effort, true cost'][1][i]) for i in big])
