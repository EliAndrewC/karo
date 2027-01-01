# Whether the samples of processor wait and speed tell what S2505's fixed compile, timed every two minutes, told; and which goes closer with tasks handed in.
import os,json,statistics as st,calendar,time,glob,itertools,bisect
T=lambda u:calendar.timegm(time.strptime(u[:19],'%Y-%m-%dT%H:%M:%S'))
R=[dict(zip(('utc','wall'),l.split())) for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'compiles.tsv')) if l[0]=='2']
a0,b0=T(R[0]['utc']),T(R[-1]['utc'])
done=[T(json.loads(l)['utc']) for l in open('/karo/.git/builder-pool.log') if '"event":"done"' in l or '"event": "done"' in l]
S=[]
for f in sorted(glob.glob('/karo/.git/karo-events/samples/mem-samples*.jsonl')):
    for l in open(f):
        t=T(l[8:28])
        if a0-60<=t<=b0+60:
            v=json.loads(l)
            if v.get('own',{}).get('cpu_some'): S.append((t,v['own']['cpu_some'][1],v.get('cpu_ghz') or 0,len(v['held'])))
S.sort(); ST=[s[0] for s in S]
rank=lambda x:[sorted(x).index(v)+(sorted(x).count(v)-1)/2 for v in x]
rc=lambda a,b:round(st.correlation(rank(a),rank(b)),2)
C=[(T(r['utc']),float(r['wall'])) for r in R]
P=[]
for t,w in C:
    i=bisect.bisect(ST,t); s=S[max(0,i-3):i+1]
    if s and abs(s[-1][0]-t)<40: P.append((w,st.mean(x[1] for x in s),st.mean(x[2] for x in s)))
print('compiles',len(P),'of',len(C),'| rank corr of one compile with stall',rc([p[0] for p in P],[p[1] for p in P]),'with 1/speed',rc([p[0] for p in P],[1/p[2] for p in P]),'with (1+stall/12)/speed',rc([p[0] for p in P],[(1+p[1]/12)/p[2] for p in P]))
for m in (30,60,120):
    rows=[]; t=a0
    while t+m*60<=b0:
        c=[x[1] for x in C if t<=x[0]<t+m*60]; s=[x for x in S if t<=x[0]<t+m*60]
        h=st.mean(x[3] for x in s); k=st.mean(x[1] for x in s); g=st.mean(x[2] for x in s)
        rows.append((h,st.median(c),h/st.median(c),h*g/(1+k/12),sum(t<=d<t+m*60 for d in done)*60/m)); t+=m*60
    L=[r[4] for r in rows]; pr=[(a,b) for a,b in itertools.combinations(rows,2) if a[4]!=b[4]]
    print(m,'min,',len(rows),'stretches: with tasks an hour: builders',rc([r[0] for r in rows],L),'quotient by compile',rc([r[2] for r in rows],L),'by stall and speed',rc([r[3] for r in rows],L),'| the two with each other',rc([r[2] for r in rows],[r[3] for r in rows]),'| compile with stall-and-speed time',rc([r[1] for r in rows],[r[0]/r[3] for r in rows]))
    print('   pairs of stretches the quotient puts in the right order:',sum((a[2]-b[2])*(a[4]-b[4])>0 for a,b in pr),'of',len(pr),'; by stall and speed',sum((a[3]-b[3])*(a[4]-b[4])>0 for a,b in pr))
# how wide the middle of an hour's compiles is, redrawn
import random; random.seed(1)
t=a0
while t+3600<=b0:
    c=[x[1] for x in C if t<=x[0]<t+3600]; d=sorted(st.median(random.choices(c,k=len(c))) for _ in range(2000)); print('   hour',time.strftime('%H:%M',time.gmtime(t)),len(c),'compiles, middle %.1f, 95 in 100 redrawn %.1f to %.1f'%(st.median(c),d[50],d[1950])); t+=3600
k=[p[0]*p[2]/(1+p[1]/12) for p in P]; K=st.median(k); print('seconds at 1 GHz and no wait',round(K,2))
t=a0
while t+3600<=b0:
    c=[x[1] for x in C if t<=x[0]<t+3600]; s=[x for x in S if t<=x[0]<t+3600]
    print('   hour',time.strftime('%H:%M',time.gmtime(t)),'timed middle',round(st.median(c),1),'reckoned',round(K*(1+st.mean(x[1] for x in s)/12)/st.mean(x[2] for x in s),1)); t+=3600
