import json,collections,datetime as dt,statistics as S,re
T=lambda s: dt.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
A='2026-12-16'
R=[]
for l in open('/karo/.git/karo-lane/lane.jsonl',errors='replace'):
    try:r=json.loads(l)
    except:continue
    if r.get('utc','')>=A and str(r.get('id') or r.get('batch') or '').startswith('check-'): R.append(r)
B=collections.OrderedDict()
for r in R: B.setdefault(r.get('id') or r.get('batch'),[]).append(r)
q=lambda v,p: round(sorted(v)[min(len(v)-1,int(len(v)*p))],1) if v else None
rows=[]
for i,E in B.items():
    snap=next((e for e in E if e['event']=='snapshot'),None)
    if not snap: continue
    runs=[e for e in E if e['event']=='run']
    if not runs: continue
    f=runs[0]; red=f.get('code')!=0
    rest=runs[1:]; ej=[e for e in E if e['event']=='eject']; at=[e.get('how') for e in E if e['event']=='attribute']
    ta=[e for e in E if e['event'] in('test-again','asked-again')]
    rows.append(dict(id=i,t=T(snap['utc']),n=len(snap['changes']),red=red,first=f.get('minutes') or 0,t1=T(f['utc']),search=sum(e.get('minutes') or 0 for e in rest),nr=len(rest),ej=ej,at=at,ta=len(ta),prom=[T(e['utc']) for e in E if e['event']=='promoted'],end=max(T(e['utc']) for e in E if e['event'] in('run','eject','promoted','attribute')),reds=f.get('red')))
def show(rows,lab):
    red=[r for r in rows if r['red']]; print('##',lab,'batches',len(rows),'red',len(red),'%.0f%%'%(100*len(red)/max(1,len(rows))),'| changes a batch median',q([r['n'] for r in rows],.5),'p90',q([r['n'] for r in rows],.9),'| first-run minutes median',q([r['first'] for r in rows],.5))
    if not red: return
    print('  red batches: changes median',q([r['n'] for r in red],.5),'with one change',sum(r['n']==1 for r in red),'; how placed',collections.Counter(a for r in red for a in (r['at'] or ['-'])[:1]).most_common())
    w=[(r['end']-r['t1'])/60 for r in red]
    print('  after the first red: run-minutes total',round(sum(r['search'] for r in red)),'median',q([r['search'] for r in red],.5),'p90',q([r['search'] for r in red],.9),'max',q([r['search'] for r in red],1),'| clock to its end median',q(w,.5),'p90',q(w,.9),'sum h',round(sum(w)/60,1))
    print('  extra runs a red: ',collections.Counter(min(r['nr'],6) for r in red).most_common(),'| ejected none/1/2+',sum(not r['ej'] for r in red),sum(len(r['ej'])==1 for r in red),sum(len(r['ej'])>1 for r in red),'| first runs total h',round(sum(r['first'] for r in rows)/60,1))
show(rows,'since 12-16'); 
for a,b in(('2026-12-16','2026-12-23'),('2026-12-23','2026-12-27'),('2026-12-27','2026-12-31')): show([r for r in rows if T(a+'T00:00:00Z')<=r['t']<T(b+'T00:00:00Z')],a+' to '+b)
# develop's delay: from first red to next promotion by anyone
P=sorted(T(r['utc']) for r in R if r['event']=='promoted')
import bisect
d=[]
for r in rows:
    if r['red']:
        k=bisect.bisect(P,r['t1']); 
        if k<len(P): d.append((P[k]-r['t1'])/60)
print('first red -> next promotion of anything: median',q(d,.5),'p90',q(d,.9))
ej=[(e['repair'],T(e['utc']),e.get('batch')) for r in rows for e in r['ej'] if e.get('repair')]
# repairs: take->done in pool log
took={};done={};
for p in('/diagram/.git/builder-pool.log','/karo/.git/builder-pool.log'):
    try: L=open(p,errors='replace')
    except: continue
    for l in L:
        try:e=json.loads(l)
        except:continue
        if e.get('event')=='brief' and e.get('repair'): took.setdefault(e['repair'],T(e['utc']))
        if e.get('event')=='done' and e.get('repair_of'):
            for x in str(e['repair_of']).split(): done.setdefault(x,T(e['utc']))
x=[(done[i]-t)/60 for i,t,_ in ej if i in done]; y=[(done[i]-took[i])/60 for i,t,_ in ej if i in done and i in took]; z=[(took[i]-t)/60 for i,t,_ in ej if i in took]
print('ejections',len(ej),'distinct repairs',len({i for i,_,_ in ej}),'| eject->repair handed in: n',len(x),'median',q(x,.5),'p90',q(x,.9),'| builder time median',q(y,.5),'p90',q(y,.9),'| wait for a builder median',q(z,.5),'p90',q(z,.9))
json.dump(rows,open('/home/agent/.claude/jobs/dee7e504/tmp/prom.json','w'))
