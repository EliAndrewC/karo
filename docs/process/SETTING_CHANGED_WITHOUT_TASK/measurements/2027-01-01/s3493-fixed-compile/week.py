# Over the whole log of samples: whether builders over a fixed compile's reckoned time goes with tasks handed in, and how many turns it needs.
import json,statistics as st,calendar,time,glob,itertools,collections as C,re,math
T=lambda u:calendar.timegm(time.strptime(u[:19],'%Y-%m-%dT%H:%M:%S'))
H=C.defaultdict(list); K=C.defaultdict(list)
for f in glob.glob('/karo/.git/karo-events/samples/mem-samples*.jsonl'):
    for l in open(f):
        g=re.search(r'"cpu_ghz":([0-9.]+)',l); o=re.search(r'"own":\{.*?"cpu_some":\[[0-9.]+,([0-9.]+)',l); h=re.search(r'"held":\[(.*?)\]',l)
        if g and o and h:
            t=T(l[8:28]); H[t//1800].append((h[1].count('"')//2,float(o[1]),float(g[1])))
done=C.Counter()
for l in open('/karo/.git/builder-pool.log'):
    if '"event":"done"' in l or '"event": "done"' in l: done[T(json.loads(l)['utc'])//1800]+=1
def stretch(ks):
    s=[x for k in ks for x in H.get(k,[])]
    if len(s)<90*len(ks): return None
    b,k,g=(st.mean(x[i] for x in s) for i in range(3)); r=6.0*(1+k/12)/g
    return b,r,b/r,sum(done[k] for k in ks)*2/len(ks)
rank=lambda x:[sorted(x).index(v)+(sorted(x).count(v)-1)/2 for v in x]
rc=lambda a,b:round(st.correlation(rank(a),rank(b)),2)
ks=sorted(H); print('from',time.strftime('%F %H:%M',time.gmtime(ks[0]*1800)),'to',time.strftime('%F %H:%M',time.gmtime(ks[-1]*1800)))
for n in (1,2,4):
    rows=[r for i in range(ks[0],ks[-1]-n+1,n) if (r:=stretch(range(i,i+n))) and r[0]>=3 and r[3]>0]
    L=[r[3] for r in rows]; pr=[(a,b) for a,b in itertools.combinations(rows,2) if a[3]!=b[3] and a[2]!=b[2]]
    print(n/2,'h:',len(rows),'stretches, 3 builders or more; rank with tasks/h: builders',rc([r[0] for r in rows],L),'compile time',rc([r[1] for r in rows],L),'builders over it',rc([r[2] for r in rows],L),'; pairs in the right order %.0f%%'%(100*sum((a[2]-b[2])*(a[3]-b[3])>0 for a,b in pr)/len(pr)))
    # turns: neighbouring stretches one after the other, the scatter of log ratio with nothing set (or little)
    for nm,i in (('compile time',1),('builders over it',2),('tasks/h',3)):
        d=[math.log(b[i]/a[i]) for a,b in zip(rows,rows[1:])]; sd=st.pstdev(d)/math.sqrt(2)
        print('    ',nm,'scatter of one stretch %.0f%%; stretches a side to show 20%%: %.0f'%(100*sd,2*(2.8*sd/math.log(1.2))**2))
