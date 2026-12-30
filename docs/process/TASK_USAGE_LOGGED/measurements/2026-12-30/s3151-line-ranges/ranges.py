# S3151: the reading turns that make ttt told as joinable, and of them those that read a line range whose numbers the search before printed.
# Read-only. usage: ranges.py <ISO since>   a line for each such turn, then the counts
import json,re,sys,glob,os,collections
since=sys.argv[1]; full=len(sys.argv)>2
def names(t):
    return [w for w in re.split(r'[^A-Za-z0-9_\-./]+',t) if len(w)>5 and re.search(r'[/._-]',w) and not w.startswith('-')]
def text(c):
    if isinstance(c,str): return c
    return '\n'.join(x.get('text','') for x in c or [] if isinstance(x,dict))
def kind(calls):
    ks=[]
    for n,i in calls:
        c=i.get('command','')
        if n in('Edit','Write'):
            p=i.get('file_path',''); ks.append('report' if 'karo-reports' in p else 'plan' if re.search(r'specs/|plan\.md',p) else 'edit'); continue
        if n=='Agent': ks.append('review-start'); continue
        if n!='Bash': ks.append('read'); continue
        for pat,k in [(r'make builder-done','hand-in'),(r'make wait-reply','wait-review'),(r'make decide','decide'),(r'make builder-checks','checks'),(r'make rust-test|make crate-checks','test'),(r'karo-reports.*<<|> *\S*karo-reports','report'),(r'make task-add','task-add')]:
            if re.search(pat,c): ks.append(k)
        if re.search(r"<<|sed -i|perl -\S*i",c): ks.append('plan' if re.search(r'specs/open',c) and not re.search(r'rust/|scripts/',c) else 'edit')
        elif not re.search(r'make (builder-done|wait-reply|decide|builder-checks|rust-test|crate-checks|task-add)',c):
            ks.append('make' if re.search(r'\bmake (?!plan-section)',c) else 'read')
    return '+'.join(sorted(set(ks)))
RANGE=re.compile(r'(?<![A-Za-z0-9,])(\d+),(\d+)p(?![A-Za-z0-9,])'); LINE=re.compile(r'^(?:([^\s:=]+)([:=]))?(\d+)(?(2)\2|[:=](?!\d))')
def parts(c): return [m for m in re.findall(r"""(?:'[^']*'|"[^"]*"|[^;|&\n'"])+""",c)]
def filenames(t): return [w for w in re.split(r"""[\s/'";=()]+""",t) if '.' in w and not w.endswith('.')]
def lines_given(asked,search,txt,said):
    for p in parts(asked):
        rs=[r for r in ((int(a),int(b)) for a,b in RANGE.findall(p)) if r[0]>1]
        fs=filenames(p) or filenames(asked)
        for l in txt.split('\n') if rs else []:
            m=LINE.match(l)
            if m and any(a<=int(m[3])<=b for a,b in rs) and (any(f in search for f in fs) if not m[1] else m[1].split('/')[-1] in fs) and l not in said: return (l[:90],p[:110])
    return False
rng=collections.Counter(); left=[]; hit=[]
tasks=0; allturns=0; cnt=collections.Counter(); per=[]; ex=collections.defaultdict(list)
for f in glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-b[0-9]*/*.jsonl')):
    L=[]
    for l in open(f):
        try:L.append(json.loads(l))
        except: pass
    ts=[x['timestamp'] for x in L if 'timestamp' in x]
    if not ts or ts[0]<since: continue
    m=next((re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\w+)',text(x['message']['content'])) for x in L if x.get('type')=='user' and 'BUILDER-BRIEF' in text(x['message']['content'])),None)
    if not m: continue
    turns=[];res={};ids={}
    for x in L:
        if x.get('type')=='assistant':
            i=x['message']['id']
            if i not in ids: ids[i]=len(turns); turns.append([])
            for c in x['message']['content']:
                if c['type']=='tool_use': turns[ids[i]].append((c['name'],c['input'],c['id']))
        elif x.get('type')=='user' and isinstance(x['message']['content'],list):
            for c in x['message']['content']:
                if c.get('type')=='tool_result': res[c['tool_use_id']]=(text(c.get('content')),bool(c.get('is_error')))
    turns=[t for t in turns if t]
    done=any('builder-done' in json.dumps(c[1]) for t in turns for c in t)
    if not done: continue
    tasks+=1; allturns+=len(turns); said=''; prev=None; n=0
    for k,t in enumerate(turns):
        now=kind([c[:2] for c in t]); raw='\n'.join(c[1].get('command','') for c in t); asked='\n'.join(json.dumps(c[1]) for c in t); txt='\n'.join(res.get(c[2],('',0))[0] for c in t); red=any(res.get(c[2],('',0))[1] for c in t)
        if prev:
            was,ptxt,pred,pc=prev; R={'read'}
            new=any(w in ptxt and w not in said for w in names(asked))
            ok= not pred and ((was=='read' and now=='read' and not new) or was in('edit','plan','report','edit+plan','read+edit','edit+read','plan+read'))
            if ok and was=='read' and now=='read':
                r=bool(RANGE.search(asked)); g=lines_given(raw,praw,ptxt,said); rng[('range' if r else 'no range','given' if g else 'not given')]+=1
                if g: print(m[2],k+1,g)
                if r: (hit if g else left).append((m[2],k+1,pc[-700:],ptxt[:250],asked[:600]))
            if ok:
                n+=1; cnt[(was,now)]+=1; ex[(was,now)].append((m[2],k+1,pc[-1500:],asked[:1500],ptxt[-300:]))
        said+=(prev[1]+prev[3]) if prev else ''; prev=(now,txt,red,asked); praw=raw
    per.append((m[2],m[3],n,len(turns)))
print(tasks,'builders',allturns,'turns',sum(p[2] for p in per),'joinable'); print(rng)
