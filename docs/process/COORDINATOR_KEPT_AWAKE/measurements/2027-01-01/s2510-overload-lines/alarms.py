# finds how often and how long the machine was overloaded in a week of samples, at several lines
import json,glob,datetime as D
R=[]
for f in glob.glob('/karo/.git/karo-events/samples/mem-samples*.jsonl'):
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        g=lambda p,k:(r.get(p,{}).get(k) or [0,0,0])
        t=D.datetime.fromisoformat(r['utc'].replace('Z','+00:00')).timestamp()
        R.append((t,{k:max(g('host',k)[2],g('own',k)[2]) for k in('io_full','cpu_some','mem_full')},{k:g('own',k)[2] for k in('io_full','cpu_some','mem_full')},r.get('host_busy_us'),r.get('host_idle_us')))
R.sort(key=lambda x:x[0])
print(len(R),R[0][0],R[-1][0],(R[-1][0]-R[0][0])/86400,'days')
T=[r[0] for r in R]
def alarms(c,i,m,L,Q):
    lo=0;s=[0,0,0];out=[];last=-1e18;L*=60;Q*=60
    for n,r in enumerate(R):
        v=(r[1]['cpu_some'],r[1]['io_full'],r[1]['mem_full'])
        s=[a+b for a,b in zip(s,v)]
        while T[lo]<=r[0]-L:
            u=R[lo][1];s=[s[0]-u['cpu_some'],s[1]-u['io_full'],s[2]-u['mem_full']];lo+=1
        k=n-lo+1
        if k<L/10*.5: continue
        by=[x for x,a,b in zip(('cpu','disk','mem'),s,(c,i,m)) if a/k>=b]
        if by:
            if r[0]-last>Q: out.append([r[0],r[0],set()])
            out[-1][1]=r[0];out[-1][2]|=set(by);last=r[0]
    return out
d=(T[-1]-T[0])/86400
for c,i,m in((50,20,5),(50,15,5),(60,20,10),(50,20,4),(55,20,5)):
    for L in(10,15,20):
        for Q in(30,60):
            a=alarms(c,i,m,L,Q);print(c,i,m,'len',L,'quiet',Q,'alarms',len(a),round(len(a)/d,1),'a day')
for a in alarms(50,20,5,10,60):print(D.datetime.fromtimestamp(a[0],D.UTC).strftime('%m-%d %H:%M'),round((a[1]-a[0])/60),'min',sorted(a[2]))
over=lambda r:r[1]['cpu_some']>=50 or r[1]['io_full']>=20 or r[1]['mem_full']>=5
sp=[]
for r in R:
    if over(r):
        if sp and r[0]-sp[-1][1]<=300: sp[-1][1]=r[0]
        else: sp.append([r[0],r[0]])
AA=alarms(50,20,5,10,60)
short=[x for x in sp if x[1]-x[0]<600]; lng=[x for x in sp if x[1]-x[0]>=600]
print('spells',len(sp),'under ten minutes',len(short),'of them beside an alarm',sum(any(x[0]-60<=a[0]<=x[1]+600 for a in AA) for x in short),'longer',len(lng),'inside an alarm',sum(any(a[0]-600<=x[1] and x[0]<=a[1]+600 for a in AA) for x in lng))
