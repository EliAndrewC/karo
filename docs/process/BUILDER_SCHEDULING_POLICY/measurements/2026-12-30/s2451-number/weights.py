# The order as a number, against the order that stands and S2456's five classes, on minutes and tokens side by side (goal2.md).
import random,statistics as st,sys
import replay2 as r
T=r.T
# percent of a week's spend, read by hand from the filing text: the saving where it says one, else what it works on
PCT={'S2544':12.6,'S2546':10.9,'S2548':23.6,'S2550':6.9,'S2552':9.9,'S2554':1.6,'S2555':5.0,'S2556':2.2,'S2609':5.9,'S2601':3.0,'S2589':.6,'S2588':2.0}
for x in T.values():
    x['pct']=PCT.get(x['id'],0.); x['te']='Token-efficiency' in x['type'] or x['pct']>0
    x['saves']=x['text']>0 or x['te'] or x['perf']
def head(x): return 0 if x['block'] else 1 if x['gm'] else 2
def five(x,t):
    c=0 if x['sev']=='B' else 1 if x['saves'] else 2 if x['sev']=='C' else 3
    return (head(x),c,x['n'])
def number(per_pct=2.,per_min=.01,pts=(400,300,200,100,0),age=0,size=100):
    # size: how many points one point of saving is worth; a saving of 1% of a week's spend is per_pct*size, 100 min/day is size
    def key(x,t):
        s=pts[0] if x['sev']=='B' else 0
        if x['saves']: s=max(s,pts[1])
        s=max(s,pts[2] if x['sev']=='C' else pts[4] if x['sev']=='D' and not x['saves'] else pts[3])
        s+=size*(per_pct*x['pct']+per_min*x['text'])
        if age: s+=age*(r.F(t)-r.F(x['f']))/100
        return (head(x),-s,x['n'])
    return key
def typed(base,extra):
    def key(x,t):
        h,s,n=base(x,t); return (h,s-(extra if x['meas'] else 0),n)
    return key
pol={'what happened':None,'the order that stands':r.stands(),'five classes':five}
for size in (5,10,20,50):
    pol['size %d'%size]=number(2,size=size)
for age in (1,2,5,10,20): pol['size 10, age %d'%age]=number(2,size=10,age=age)
for m in (50,150): pol['size 10, age 5, measurement +%d'%m]=typed(number(2,size=10,age=5),m)
pol['size 10, 1% = 100 min/day']=number(1,size=10); pol['size 10, 1% = 400']=number(4,size=10)
W={}
for n,k in pol.items():
    if k is None: s={i:x['start'] for i,x in T.items() if x['start']}; f={i:r.R[i].get('done',r.T1) for i in s}
    else: s,f=r.run(k)
    W[n]=(s,{i:r.F(min(f.get(i,r.T1),r.T1))-r.F(T[i]['f']) for i in T})
mins=[i for i in T if T[i]['text']]; tok=[i for i in T if T[i]['pct']]
days=(r.sec(r.T1)-r.sec(r.T0))/86400; week=r.N/days*7
rn=random.Random(3)
def rng(ids,v,n,base='five classes'):
    d=[]
    for _ in range(1000):
        k=rn.choices(ids,k=len(ids)); a=sum(W[n][1][i]*v(i) for i in k); b=sum(W[base][1][i]*v(i) for i in k); d.append(100*(a/max(b,1e-9)-1))
    d.sort(); return '%+.0f..%+.0f%%'%(d[50],d[950])
half={i:(.1 if rn.random()<.5 else 1) for i in tok}
print('window',r.T0,r.T1,'tasks',len(T),'finished',r.N,'saying minutes',len(mins),'saying tokens',len(tok),'token work',sum(x['te'] for x in T.values()),'saves',sum(x['saves'] for x in T.values()),'critical',sum(x['sev']=='B' for x in T.values()))
print('%-36s %-26s %-26s %-8s %-14s %s'%('order','minutes lost/100','points of a week lost','at 1/10','critical: mid, longest','not started: critical, saving, other bug, theoretical, rest'))
grp=lambda x:0 if x['sev']=='B' else 1 if x['saves'] else 2 if x['sev']=='C' else 3 if x['sev']=='D' else 4
for n,(s,w) in W.items():
    m=lambda i:T[i]['text']/r.DAY/r.N*100
    a=sum(w[i]*m(i) for i in mins); b=sum(w[i]*T[i]['pct']/week for i in tok); c=sum(w[i]*T[i]['pct']*half[i]/week for i in tok)
    q=sorted(r.F(s.get(i,r.T1))-r.F(T[i]['f']) for i in T if T[i]['sev']=='B')
    ns=[sum(i not in s for i in T if grp(T[i])==g) for g in range(5)]
    print('%-36s %-26s %-26s %-8.2f %-14s %s'%(n,'%.0f %s'%(a,rng(mins,m,n)),('%.2f %s'%(b,rng(tok,lambda i:T[i]['pct'],n))) if tok else '-',c,(st.median(q),q[-1]) if q else '-',ns))
if len(sys.argv)>1:
    k=number(2); o=sorted((x for x in T.values() if not x['start']),key=lambda x:k(x,r.T1))
    for x in o[:12]+o[-8:]: print(x['id'],-k(x,r.T1)[1],k(x,r.T1)[0],x['sev'],x['text'],x['pct'],r.R[x['id']]['title'][:100])
