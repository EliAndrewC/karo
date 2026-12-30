# S3141: the turns of finished builders that use nothing the turn before first showed, by the rule of story.rs `turns`. Read-only.
# usage: pairs.py <ISO since> [full]   prints the turns and the distinct task ids of each (kind before -> kind now); `full` prints each pair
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
        now=kind([c[:2] for c in t]); asked='\n'.join(json.dumps(c[1]) for c in t); txt='\n'.join(res.get(c[2],('',0))[0] for c in t); red=any(res.get(c[2],('',0))[1] for c in t)
        if prev:
            was,ptxt,pred,pc=prev; R={'read'}
            new=any(w in ptxt and w not in said for w in names(asked))
            ok= not pred and ((was=='read' and now=='read' and not new) or was in('edit','plan','report','edit+plan','read+edit','edit+read','plan+read'))
            if ok:
                n+=1; cnt[(was,now)]+=1; ex[(was,now)].append((m[2],k+1,pc[-1500:],asked[:1500],ptxt[-300:]))
        said+=prev[1]+prev[3] if prev else ''; prev=(now,txt,red,asked)
    per.append((m[2],m[3],n,len(turns)))
print(tasks,'builders',allturns,'turns',sum(p[2] for p in per),'joinable')
for (a,b),n in cnt.most_common(30): print(n,len({e[0] for e in ex[(a,b)]}),a,'->',b)
second=sum(e[1]==2 for e in ex[('read','read')])  # one a builder
print('builders whose second turn read, using no name the first showed:',second,'of',tasks)
if full:
    for (a,b) in [k for k,_ in cnt.most_common(9)]:
        for e in ex[(a,b)][:14]: print('\n#####',a,'->',b,e[0],'turn',e[1],'\nWAS',e[2][:600],'\nGOT',e[4],'\nNOW',e[3][:600])
