# splits the 13 compiling runs of the trial into compile, wait, tests, steps recorded but of no kind, and seconds no record covers
import json,datetime as d,collections
t=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
RUNS=[1745531,1806850,2016914,2091870,2377856,2735447,2782854,2899110,3071394,3105683,3270423,3292990,3353247]
WRAP={'shared-build','shared-began','run'}
ev=[];seen=set()
for f in ('538-coverage-overhaul','_unassigned','standalone-tasks'):
    for l in open('/karo/.git/karo-events/%s.jsonl'%f):
        if '"Phase"' not in l or l in seen: continue
        seen.add(l); r=json.loads(l)
        if 't0' in r and 't1' in r and '2027-01-01T02:56'<=r['t0']<'2027-01-01T04:15' and (r.get('sid','').startswith('19d8901c') or str(r.get('clone','')).endswith('/b2')): ev.append(r)
def kind(r):
    s=r['step']
    if s=='slot-wait': return 0,'WAIT'
    if s in('build','cover-build','tool-build','check'): return 1,'COMPILE'
    if s in('test','cover-run'): return 2,'TESTS'
    if s in WRAP or s=='shared-build': return 9,'(inside %s only)'%s
    return 3,r['src']+' '+s
tot=collections.Counter();gaps=[];W=0
for n in RUNS:
    own=[r for r in ev if r.get('run')==n]
    mk=own[0]['make']; a=min(t(r['t0']) for r in own); z=max(t(r['t1']) for r in own)
    near=[r for r in ev if r.get('run') is None and r.get('make')==mk]
    st=[r for r in near if r['step']=='run-start' and a-30<t(r['t0'])<=a+1]
    kp=[r for r in near if r['step']=='run-keep' and z-2<=t(r['t0'])<z+40]
    A=min([a]+[t(r['t0']) for r in st]); Z=max([z]+[t(r['t1']) for r in kp]); W+=Z-A
    use=own+[r for r in near if t(r['t0'])>=A-.01 and t(r['t1'])<=Z+.01]
    pts=sorted({A,Z}|{x for r in use for x in(t(r['t0']),t(r['t1'])) if A<x<Z})
    c=collections.Counter(); g=[]
    for p,q in zip(pts,pts[1:]):
        h=[r for r in use if t(r['t0'])<=p and t(r['t1'])>=q]
        k=min((kind(r)[0],t(r['t1'])-t(r['t0']),kind(r)[1]) for r in h)[2] if h else 'NO RECORD'
        c[k]+=q-p
        if k=='NO RECORD' or k.startswith('('):
            if g and abs(g[-1][1]-p)<.01: g[-1][1]=q
            else: g.append([p,q])
    for p,q in g:
        if q-p>=1.5:
            b=[r for r in use if t(r['t1'])<=p+.01]; e=[r for r in use if t(r['t0'])>=q-.01]
            gaps.append((round(q-p,1),n,mk,round(p-A),max(b,key=lambda r:t(r['t1']))['step'] if b else '-',min(e,key=lambda r:t(r['t0']))['step'] if e else 'end'))
    tot+=c; print(n,mk,round(Z-A,1),{k:round(v,1) for k,v in c.most_common(9)})
print('\nwall min',round(W/60,2)); [print('%7.1f s %5.2f min %s'%(v,v/60,k)) for k,v in tot.most_common()]
print('\ngaps'); [print(*g) for g in sorted(gaps,reverse=True)]
print('\nedges: seconds from the call that began the run to its first record, and from its last record to the end of the call that followed it out')
calls=[];use={}
for l in open('/home/agent/.claude/projects/-karo--worktrees-b2/19d8901c-e914-438f-9b4e-426374c60685.jsonl'):
    r=json.loads(l)
    if 'timestamp' not in r: continue
    c=(r.get('message') or {}).get('content')
    for b in c if isinstance(c,list) else []:
        if b.get('type')=='tool_use': use[b['id']]=(t(r['timestamp']),json.dumps(b['input']))
        if b.get('type')=='tool_result' and b['tool_use_id'] in use:
            a,i=use[b['tool_use_id']]
            if ' make ' in i or 'make' in i: calls.append((a,t(r['timestamp'])))
E1=E2=E3=0
for n in RUNS:
    own=[r for r in ev if r.get('run')==n]; mk=own[0]['make']
    a=min(t(r['t0']) for r in own); z=max(t(r['t1']) for r in own)
    near=[r for r in ev if r.get('run') is None and r.get('make')==mk]
    A=min([a]+[t(r['t0']) for r in near if r['step']=='run-start' and a-30<t(r['t0'])<=a+1])
    Z=max([z]+[t(r['t1']) for r in near if r['step']=='run-keep' and z-2<=t(r['t0'])<z+40])
    c0=max((c for c in calls if c[0]<=A+.5),key=lambda c:c[0]); c1=[c for c in calls if c[1]>=Z-1]
    c1=min(c1,key=lambda c:c[1])
    mid=sum(max(0,min(q[0],Z)-max(p[1],A)) for p,q in zip(calls,calls[1:]))
    E1+=A-c0[0];E2+=c1[1]-Z;E3+=mid
    print(n,round(A-c0[0],1),round(c1[1]-Z,1),'between its calls',round(mid,1))
print('sum',round(E1,1),round(E2,1),round(E3,1),'| wall with edges, min',round((W+E1+E2)/60,2))
