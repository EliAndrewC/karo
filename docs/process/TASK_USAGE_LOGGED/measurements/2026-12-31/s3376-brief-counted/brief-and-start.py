# for each builder's transcript since 12-24, finds its brief and that brief's logged run, and prints how long the brief and the start took
import json,glob,datetime as d,os,collections
p=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[]
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"builder-brief"' in l and '"Phase"' in l:
            try:r=json.loads(l)
            except:continue
            if r.get('step')=='run':R.append((p(r['t0']),p(r['t1']),r.get('code')))
B=collections.defaultdict(list);T=collections.defaultdict(list)
for l in open('/karo/.git/builder-pool.log'):
    try:r=json.loads(l)
    except:continue
    if r.get('event') in('brief','take'):(B if r['event']=='brief' else T)[r['tree'].split('/')[-1]].append((p(r['utc']),r['detail'],r.get('repair')))
S=[]
for f in glob.glob('/home/agent/.claude/projects/-karo--worktrees-*/*.jsonl')+glob.glob('/home/agent/.claude/projects/-diagram--worktrees-*/*.jsonl'):
    t=f.split('/')[-2].split('worktrees-')[1]
    if t not in B:continue
    b=0;a=None
    for i,l in enumerate(open(f,errors='replace')):
        if i>40:break
        try:r=json.loads(l)
        except:continue
        b=b or r.get('agentSetting')=='builder'
        if a is None and r.get('timestamp'):a=p(r['timestamp'])
    if b and a:S.append((a,t))
S=sorted(set(S))
prev={};day=collections.defaultdict(lambda:collections.defaultdict(list))
for a,t in S:
    c=[x for x in B[t] if x[0]<=a+1 and x[0]>prev.get(t,0)];prev[t]=a
    k=d.datetime.fromtimestamp(a,d.timezone.utc).strftime('%m-%d');D=day[k]
    if not c:D['nobrief'].append(a);continue
    if len(c)>1:D['more'].append(len(c))
    br=c[-1][0];D['brief-first'].append(a-br)
    tk=[x[0] for x in T[t] if x[0]<=br]
    if tk:D['take-brief'].append(br-tk[-1])
    r=[x for x in R if x[0]<br+1 and x[1]>=br and br-x[0]<30]
    if r:
        r=max(r,key=lambda x:(round(x[0]),x[1]));D['start-brief'].append(br-r[0]);D['run'].append(r[1]-r[0]);D['run-first'].append(a-r[1])
for k in sorted(day):
    print(k)
    for n,v in day[k].items():
        v=sorted(v);print('  ',n,len(v),*(round(v[int(q*(len(v)-1))],1) for q in(0,.1,.5,.9,.95,1)) if n!='nobrief' else '')
import sys
for t in sys.argv[1:]:
    tr=set()
    for l in open('/karo/.git/builder-pool.log'):
        if '"brief"' in l and '"%s"'%t in l:
            r=json.loads(l);print(t,r['utc'],r['tree'],[round(a-p(r['utc']),1) for a,x in S if x==r['tree'].split('/')[-1] and a>=p(r['utc'])-1][:1])
