# How often tasks at work at once met in a file or stopped a hand-in, and which of those pairs their named paths or their rule's decision
# foretell: python3 apart.py <start, ISO UTC>. A pair: one task handed out while the other held its tree. The last three lines are the
# figures of S958's looks. Reads builder-pool.log, lane.jsonl and the tasks' files; writes nothing.
import json,re,subprocess,sys,collections
root,since=__file__.split('/docs/process/')[0] if __file__.startswith('/') else '.',sys.argv[1]
def git(*a): return subprocess.run(['git','-C',root,*a],capture_output=True,text=True).stdout
common=git('rev-parse','--path-format=absolute','--git-common-dir').strip()
files=git('ls-files').split('\n')
crates=sorted({f[:-11] for f in files if f.endswith('/Cargo.toml')},key=len,reverse=True)
known=set(files)
base=collections.defaultdict(set)
for f in files:
    if f.endswith('.rs'):
        p=f.split('/')
        for c in crates:
            if f.startswith(c+'/'):
                for i in range(len(p)): base['/'.join(p[i:])].add(c)
                break
def widen(w):
    for c in crates:
        if w==c or w.startswith(c+'/src') or w.startswith(c+'/tests'): return {c}
    if re.match(r'(rust|scripts|tests|docs|\.settings|\.claude)/.',w): return set() if any(c.startswith(w.rstrip('/')+'/') for c in crates) or 'measurements' in w else {w.rstrip('/')}
    if w.endswith('.rs') and len(base[w])<=3: return base[w]
    return set()
runs=[];open_={};conf=collections.defaultdict(list)
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    if e.get('utc','')<since: continue
    d=e.get('detail','')
    if e['event']=='brief' and re.match(r'(standalone S\d+|\d+ T\d+)$',d): open_.setdefault(d,e['utc'])
    if e['event']=='release': open_.pop(d,None)   # a tree given back ends the stretch
    if e['event']=='hand-in-conflict': conf[d].append((e['utc'],[p.split(' (')[0] for p in e['paths'] if 'its rule would' not in p]))
    if e['event']=='done' and e.get('handed_in') and d in open_: runs.append((d,open_.pop(d),e['utc'],e['commit']))
where={}
for f in files:
    m=re.search(r'standalone-tasks/(S\d+)\.md$',f)
    if m: where['standalone '+m[1]]=f
    m=re.search(r'features/(\d+)-[^/]*/tasks/(?:closed/)?F\d+\.(T\d+)\.md$',f)
    if m: where[m[1]+' '+m[2]]=f
T={}
for d,a,b,c in runs:
    if d not in where: continue
    t=open(root+'/'+where[d]).read()
    h=t.split('\n---',1)[0]
    g=lambda k:(re.search(r'^'+k+r': (.*)$',h,re.M) or [0,''])[1]
    words=lambda s:set().union(*[widen(w.strip("`'\"(),;:.[]").split(':')[0]) for w in s.split()] or [set()])
    named=words(g('title')+' '+g('description'));tou=words(g('touches').replace(',',' '))
    rule={'docs/process/'+x for x in re.findall(r'\b([A-Z][A-Z_]{8,})\.',g('rule')) if g('rule').startswith('changes')}
    ed=set(x for x in git('show','--name-only','--format=','-m','--first-parent',c).split('\n') if x and not re.search(r'refs\.json|review-ledger|generated|Cargo.lock|^specs/',x))
    title=words(g('title'))
    exact={w for w in re.findall(r'[\w./-]+/[\w./-]*\w',g('title')+' '+g('description')) if w in known and 'measurements' not in w}
    serves={'docs/process/'+x for x in re.findall(r'\b([A-Z][A-Z_]{8,})\.',g('rule'))}
    T[d]=(a,b,tou,named,rule,ed,title,exact,serves)
def meet(x,y): return any(p==q or p.startswith(q+'/') or q.startswith(p+'/') for p in x for q in y)
ks=sorted(T,key=lambda k:T[k][0]);res=collections.Counter();held=collections.defaultdict(set)
for i,x in enumerate(ks):
    for y in ks[:i]:
        X,Y=T[x],T[y]
        if not(Y[0]<=X[0]<Y[1]): continue   # y held a tree when x was handed out
        same=bool(X[5]&Y[5]); stopped=any(1 for u,ps in conf[x] if set(ps)&Y[5]) or any(set(ps)&X[5] for u,ps in conf[y])
        res['pairs']+=1;res['same file']+=same;res['stopped']+=stopped
        V={'words where none, any rule':((X[2] or X[3])|X[8],(Y[2] or Y[3])|Y[8]),'the rule, changes':(X[4],Y[4]),'the rule, any verb':(X[8],Y[8]),'title alone':(X[6],Y[6]),'exact files alone':(X[7],Y[7]),'title where none, rule':((X[2] or X[6])|X[4],(Y[2] or Y[6])|Y[4]),'named where none, rule':((X[2] or X[3])|X[4],(Y[2] or Y[3])|Y[4]),'touches now':(X[2],Y[2]),'+named':(X[2]|X[3],Y[2]|Y[3]),'+named where none':(X[2] or X[3],Y[2] or Y[3]),'+rule':(X[2]|X[4],Y[2]|Y[4]),'+named+rule':(X[2]|X[3]|X[4],Y[2]|Y[3]|Y[4])}
        for k,(p,q) in V.items():
            if meet(p,q):
                res[k,'held']+=1;res[k,'same']+=same;res[k,'stopped']+=stopped;held[k].add(x)
print('tasks',len(ks),'with touches',sum(bool(T[k][2]) for k in ks),'named',sum(bool(T[k][3]) for k in ks),'rule changes',sum(bool(T[k][4]) for k in ks))
print(res['pairs'],'pairs at work at once;',res['same file'],'edit one file;',res['stopped'],'stopped a hand-in')
for k in held: print(f"{k:18} pairs held {res[k,'held']:4} of them one file {res[k,'same']:4} stopped {res[k,'stopped']:3}; tasks held {len(held[k])}")

free=lambda k:re.search('blocking|detection',open(root+'/'+where[k]).read().split('\n---',1)[0])
pairs=[(x,y) for i,x in enumerate(ks) for y in ks[:i] if T[y][0]<=T[x][0]<T[y][1]]
one=[p for p in pairs if meet(T[p[0]][8],T[p[1]][8]) and not free(p[0])]
print(f"pairs at work at once that name one decision, in %: {100*len(one)/max(1,len(pairs)):.1f}")
rows=[json.loads(l) for l in open(common+'/karo-lane/lane.jsonl') if '"run-places"' in l]
rows=[r for r in rows if r['utc']>=since]
print(f"places' lines that say one stood empty for a decision, in %: {100*sum(r['empty']>0 and 'a decision both' in str(r.get('held')) for r in rows)/max(1,len(rows)):.1f}")
print(f"tasks whose file says what they touch, in %: {100*sum(bool(T[k][2]) for k in ks)/max(1,len(ks)):.1f}")
