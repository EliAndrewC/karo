# What the wait on a decision both tasks only serve costs, beside what a stopped hand-in costs: python3 cost.py <start, ISO UTC>. Says how long
# a place stood empty while such a task waited, how many waits of the runner's record were of which verbs, and the minutes from a stopped
# hand-in to the hand-in that went through. Reads the logs and the tasks' files; writes nothing.
import contextlib,io,os,statistics as S,sys,datetime
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'verbs.py')).read().replace('__file__',repr(os.path.join(os.path.dirname(os.path.abspath(__file__)),'verbs.py')))
with contextlib.redirect_stdout(io.StringIO()): exec(src)
t=lambda u:datetime.datetime.fromisoformat(u.replace('Z','+00:00')).timestamp()
cache={}
def vb(d):
    if d not in cache: cache[d]=verbs(d) if d in where else {}
    return cache[d]
waits=collections.defaultdict(set);other=0;empt=[r for r in rows if r['empty']>0];alone=[]
for r in rows:
    got=set()
    for h in r.get('held',[]):
        m=re.match(r"(standalone S\d+|\d+ T\d+) overlaps (standalone|\d+) (\S+)'s held tree at docs/process/([A-Z_]+), a decision both",h)
        if not m: got.add('another reason');continue
        a=vb(m[1]).get(m[4]);b=[vb(m[2]+' '+x).get(m[4]) for x in m[3].split(',')];b='writes' if 'writes' in b else 'serves' if 'serves' in b else None
        k=' and '.join(sorted([str(a),str(b)]));waits[k].add((m[1],m[2]+' '+m[3]));got.add(k)
    if r['empty']>0 and 'serves and serves' in got: alone.append(r)
print('lines on places',len(rows),', one or more empty',len(empt),', of them with a wait on a decision both only serve',len(alone))
for r in alone:
    after=next((n for n in rows if n['utc']>r['utc']),None)
    print('  ',r['utc'],'empty',r['empty'],'of',r['builders'],', the next line after',round((t(after['utc'])-t(r['utc']))/60,1) if after else 'none','minutes')
print('waits in those lines, by verbs (task and tree, each once):',{k:len(v) for k,v in waits.items()})
done=collections.defaultdict(list)
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    if e['event']=='done' and e.get('handed_in') : done[e['detail']].append(e['utc'])
mins=[]
for d in [d for d in conf if conf[d]]:
    u=min(u for u,_ in conf[d]);n=[w for w in done[d] if w>=u]
    if n: mins.append((t(min(n))-t(u))/60)
print('from a stopped hand-in to the one that went through, minutes: middle',round(S.median(mins),1),'mean',round(S.mean(mins),1),'of',len(mins))
waited=[(t(T[y][1])-t(T[x][0]))/60 for x,y in pairs if set(V[x])&set(V[y]) and all(V[d][i]=='serves' for i in set(V[x])&set(V[y]) for d in(x,y)) and not meet(say(T[x]),say(T[y]))]
if waited: print('what a task would have waited for the other to be handed in, minutes: middle',round(S.median(waited),1),'mean',round(S.mean(waited),1),'of',len(waited))
