# Of the tasks handed out while another held a tree, how many named a file that tree had changed by then, and how many of those pairs
# stopped a hand-in: python3 replay.py <start, ISO UTC>. The last three lines are the figures of S3413's looks. What a tree had changed is
# read from its builders' calls in their transcripts. Reads the logs, the tasks' files and git; writes nothing.
import contextlib,glob,io,os,sys
here=os.path.abspath(__file__);top=here.split('/docs/process/')[0]
s958=top+'/docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-31/s958-held-apart/apart.py'
src=open(s958).read().replace("__file__","'"+s958+"'")
with contextlib.redirect_stdout(io.StringIO()): exec(src)   # its tasks, pairs and readers of paths
say=lambda t:(t[2] or t[3])|t[8]
pages=lambda t:{r+'/'+p for r in t[8] for p in('CLAUDE.md','history.md','ident.json')}
trees=collections.defaultdict(list)
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    if e.get('event')=='brief' and e.get('detail') in T and e['utc']==T[e['detail']][0]: trees[os.path.basename(e['tree'])].append(e['detail'])
import datetime
began=datetime.datetime.fromisoformat(since[:16]+'+00:00').timestamp()
first=collections.defaultdict(dict)
EDIT=re.compile(r'sed -i|cat >|tee |python|perl|EOF|git mv|write')
for t,ds in trees.items():
    for f in glob.glob(os.path.expanduser(f'~/.claude/projects/-*--worktrees-{t}/**/*.jsonl'),recursive=True):
        if os.path.getmtime(f)<began: continue
        for l in open(f,errors='ignore'):
            if '"tool_use"' not in l: continue
            try:e=json.loads(l)
            except: continue
            u=e.get('timestamp','')
            d=next((d for d in ds if T[d][0]<=u<T[d][1]),None)
            if not d: continue
            for b in e.get('message',{}).get('content',[]):
                if not isinstance(b,dict) or b.get('type')!='tool_use': continue
                i=b['input'];sh=b['name']=='Bash'
                if b['name'] in('Edit','Write'): s=i.get('file_path','')
                elif sh and EDIT.search(i.get('command','')): s=i['command']
                else: continue
                for p in T[d][5]:
                    if p in s or (sh and '/src/' in p and p.split('/src/')[1] in s): first[d][p]=min(u,first[d].get(p,'9'))
def wid(ed): return set(ed).union(*[widen(e) for e in ed] or [set()])
C=collections.defaultdict(collections.Counter)
early=0
for x,y in pairs:
    X,Y=T[x],T[y];now={p for p,w in first[y].items() if w<=X[0]}
    st=any(set(ps)&Y[5] for u,ps in conf[x]) or any(set(ps)&X[5] for u,ps in conf[y])
    file=bool((X[7]|pages(X))&now)
    told=meet(say(X),say(Y))
    early+=file and not told and not free(x)
    for k,v in (('the files say so (S958)',told),('the files say nothing',not told),('its named file or page changed by then',not told and file),
                ('its package changed by then',not told and (file or meet(X[2] or X[3],wid(now)))),('its package changed in the end',not told and meet(say(X),wid(Y[5])))):
        if v: C[k]['pairs']+=1;C[k]['stopped']+=st
for k,c in C.items(): print(f"{k:40} {c['pairs']:5} pairs, {c['stopped']:4} stopped")
row=[u for d in conf for u,ps in conf[d] if 'scripts/make/CLAUDE.md' in ps]
print('hand-ins stopped by scripts/make/CLAUDE.md:',len(row))
print('first edits found, in % of changed files:',round(100*sum(map(len,first.values()))/max(1,sum(len(T[d][5]) for d in T))))
print(f"handed out beside a tree that had changed its file, which neither file said, in %: {100*early/max(1,len(pairs)):.2f}")
print(f"places' lines that say one stood empty for a changed file, in %: {100*sum(r['empty']>0 and 'that tree has changed already' in str(r.get('held')) for r in rows)/max(1,len(rows)):.1f}")
print(f"tasks whose file names a file or a decision, in %: {100*sum(bool(T[k][7]|T[k][8]) for k in ks)/max(1,len(ks)):.1f}")
