# finds in how many 15 s windows of the last hours what the status line's queues are read from changed
import json,datetime,subprocess,time
L=['"batch"','"changes"','"set"','"landed"','"ejected"','"change"','"heartbeat"','"repair"','"take-main"','"with"','"into"','"run-dispatch"','"run-ended"','"run-early"']
now=time.time()
def t(u): return datetime.datetime.fromisoformat(u.replace('Z','+00:00')).timestamp()
def rows(p,toks,n):
    out=[]
    for l in open(p,errors='replace').readlines()[-n:]:
        if any(x in l for x in toks):
            try:out.append((t(json.loads(l)['utc']),l))
            except Exception:pass
    return out
lane=rows('/karo/.git/karo-lane/lane.jsonl',L,30000); alll=rows('/karo/.git/karo-lane/lane.jsonl',['"'],30000)
pool=rows('/karo/.git/builder-pool.log',['"done"','"moot"','"brief"','"take"','"make"','"adopt"'],8000)
def ref(r):
    o=subprocess.run(['git','-C','/karo','reflog','show','--date=unix','--format=%gd',r],capture_output=True,text=True).stdout
    return [(float(x.split('{')[1].split('}')[0]),'') for x in o.splitlines() if '{' in x]
S={'lane all':alll,'lane read':lane,'pool folded':pool}
for r in ['staging','develop','refs/remotes/origin/main']: S[r]=ref(r)
for h in (3,24):
    N=h*240; print(h,'h of',N)
    u=set()
    for k,v in S.items():
        w={int((now-a)//15) for a,_ in v if now-a<h*3600}
        if k!='lane all': u|=w
        print('  ',k,len(w))
    print('   union',len(u))
import collections
print(collections.Counter(json.loads(l).get('event','')+':'+str(json.loads(l).get('move','')) for a,l in lane if now-a<86400).most_common(25))
