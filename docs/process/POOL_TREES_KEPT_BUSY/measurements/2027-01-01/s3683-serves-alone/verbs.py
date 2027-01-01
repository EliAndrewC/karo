# Of the tasks at work at once whose rules name one decision, how many pairs wrote one of its pages and how many stopped a hand-in there, by
# whether each serves it or writes its rules; and how often a place stood empty for a decision: python3 verbs.py <start, ISO UTC>. Of the last
# four lines, all but the one on lines are the figures of S3683's looks. Reads the logs, the tasks' files and git; writes nothing.
import contextlib,io,os,sys
top=os.path.abspath(__file__).split('/docs/process/')[0]
s958=top+'/docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-31/s958-held-apart/apart.py'
src=open(s958).read().replace("__file__","'"+s958+"'")
with contextlib.redirect_stdout(io.StringIO()): exec(src)   # its tasks, pairs and readers of paths
def verbs(d):
    h=open(root+'/'+where[d]).read().split('\n---',1)[0]
    said=(re.search(r'^rule: (.*)$',h,re.M) or [0,''])[1].lstrip('"\'')
    out={}
    for part in said.split(';'):
        m=re.match(r'\s*(serves|changes|adds) ([^:]*)',part)
        for i in re.findall(r'([A-Z][A-Z_]+)\.',m[2]) if m else []: out[i]='serves' if m[1]=='serves' and out.get(i,'serves')=='serves' else 'writes'
    return out
V={d:verbs(d) for d in T}
say=lambda t:t[2] or t[3]
C=collections.defaultdict(collections.Counter);stops=[]
for x,y in pairs:
    shared=set(V[x])&set(V[y])
    if not shared: continue
    kind=' and '.join(sorted(['writes' if any(V[d][i]=='writes' for i in shared) else 'serves' for d in(x,y)]))
    # a decision one side writes and the other serves, of several shared
    c=C[kind];X,Y=T[x],T[y]
    paths=set().union(*[set(ps)&Y[5] for u,ps in conf[x]] or [set()],*[set(ps)&X[5] for u,ps in conf[y]] or [set()])
    page=lambda ps:{p for p in ps for i in shared if p.startswith('docs/process/'+i+'/')}
    c['pairs']+=1;c['one page of it']+=bool(page(X[5]&Y[5]));c['one file']+=bool(X[5]&Y[5]);c['stopped']+=bool(paths);c['stopped on a page of it']+=bool(page(paths))
    c['stopped on a page alone']+=bool(paths) and paths==page(paths)
    c['words meet too']+=meet(say(X),say(Y))
    if kind=='serves and serves' and paths: stops.append((x,y,sorted(shared),sorted(paths)))
for k,c in sorted(C.items()): print(k,dict(c))
for v in('serves','writes'):
    own=[(d,i) for d in T for i,w in V[d].items() if w==v]
    print(f"{v}: {len(own)} tasks and decisions;",{p:sum('docs/process/'+i+'/'+p in T[d][5] for d,i in own) for p in('history.md','ident.json','CLAUDE.md','why.md')})
if '-v' in sys.argv: print(*stops,sep='\n')
s=C['serves and serves']
print(f"only serve it: {s['pairs']} pairs, {100*s['stopped on a page of it']/max(1,s['pairs']):.1f}% stopped a hand-in on a page of it")
asked=sum(1 for x,y in pairs if set(V[x])&set(V[y]) and all(V[d][i]=='serves' for d in(x,y) for i in set(V[x])&set(V[y])) and not free(x))
print(f"pairs at work at once that only serve one decision, in %: {100*asked/max(1,len(pairs)):.1f}")
print(f"places' lines that say one stood empty for a decision, in %: {100*sum(r['empty']>0 and 'a decision both' in str(r.get('held')) for r in rows)/max(1,len(rows)):.1f}")
import datetime
at=lambda u:datetime.datetime.fromisoformat(u.replace('Z','+00:00')).timestamp()
empty=sum(at(n['utc'])-at(r['utc']) for r,n in zip(rows,rows[1:]) if r['empty']>0 and 'a decision both' in str(r.get('held')))
span=at(datetime.datetime.now(datetime.timezone.utc).isoformat())-at(since+('' if since.endswith('Z') else '+00:00'))
print(f"time a place stood empty beside a wait on a decision, in %: {100*empty/span:.2f} ({empty/60:.1f} minutes)")
print(f"tasks that serve a decision, in %: {100*sum('serves' in V[d].values() for d in T)/max(1,len(T)):.1f}")
