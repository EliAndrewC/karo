# Would the merge of a make file's targets by name (S3413, added.rs `cells`) have settled each hand-in that stopped on scripts/make/CLAUDE.md?
# python3 rows.py <start, ISO UTC>. The three sides are made again from git: ours is the page the task at last landed on, the base the page as
# staging held it at the task's brief, theirs the base with the task's own change to each row. The rule is written here a second time, in
# short. A cell of prose that both sides changed stops. Reads the pool's log and git; writes scratch files alone.
import json,os,re,subprocess,sys,tempfile
root=os.path.abspath(__file__).split('/docs/process/')[0];P='scripts/make/CLAUDE.md';since=sys.argv[1]
def git(*a): return subprocess.run(['git','-C',root,*a],capture_output=True,text=True).stdout
common=git('rev-parse','--path-format=absolute','--git-common-dir').strip()
brief={};stops=[];done={}
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    d=e.get('detail','')
    if e['event']=='brief': brief.setdefault(d,e['utc'])
    if e['event']=='hand-in-conflict' and e['utc']>=since and any(p.startswith(P) for p in e['paths']): stops.append((e['utc'],d,len([p for p in e['paths'] if 'its rule would' not in p])))
    if e['event']=='done' and e.get('handed_in'): done.setdefault(d,[]).append((e['utc'],e['commit']))
def rows(t): return {l.split('`')[1]:l[2:-2].split(' | ') for l in t.split('\n') if l.startswith('| `') and '.mk`' in l}
def listed(o,b,t):
    s=[x.split(' ') for x in(o,b,t)]
    if any(len(set(x))<len(x) or not all(re.fullmatch(r'[a-z0-9_*-]*',w) for w in x) for x in s): return None
    o,b,t=s;o=[w for w in o if w in t or w not in b]
    for n in t:
        if n not in b and n not in o: o.insert(next((i for i,w in enumerate(o) if w>n),len(o)),n)
    return ' '.join(o)
def cells(o,b,t):
    o,b,t=[x.strip('\n').split('\n') for x in(o,b,t)]
    if not len(o)==len(b)==len(t): return 'rows added or gone'
    for ol,bl,tl in zip(o,b,t):
        ro,rb,rt=[x[2:-2].split(' | ') for x in(ol,bl,tl)]
        if not(ro[0]==rb[0]==rt[0] and len(ro)==len(rb)==len(rt)) or not rb[0].endswith('.mk`'): return 'no such row'
        for x,y,z in zip(ro,rb,rt):
            if x!=y and z!=y and x!=z and listed(x,y,z) is None: return 'prose both changed: '+y[:40]
    return ''
n=ok=alone=0
for u,d,others in stops:
    c=next((c for w,c in done.get(d,[]) if w>=u),None)
    if not c: print(u,d,'never handed in, or not yet');n+=1;continue
    p=git('show',f'{c}^:{P}');a=git('show',f'{c}:{P}')
    at=git('rev-list','-1','--before='+brief[d],c+'^').strip();b=git('show',f'{at}:{P}')
    R,A,B=rows(p),rows(a),rows(b);t=b
    for k in B:
        if k in R and k in A and R[k]!=A[k] and len(B[k])==len(A[k])==3:
            new=list(B[k])
            if R[k][1]!=A[k][1]: new[1]=A[k][1]
            x,y=R[k][2].split(),A[k][2].split()
            l=[w for w in new[2].split() if not(w in x and w not in y)]
            for w in y:
                if w not in x and w not in l: l.insert(next((i for i,v in enumerate(l) if v>w),len(l)),w)
            new[2]=' '.join(l);t=t.replace('| '+' | '.join(B[k])+' |','| '+' | '.join(new)+' |')
    with tempfile.TemporaryDirectory() as q:
        f=[q+'/'+k for k in 'obt']
        for g,x in zip(f,(p,b,t)): open(g,'w').write(x)
        m=subprocess.run(['git','merge-file','-p','--diff3',*f],capture_output=True,text=True).stdout
    hunks=re.findall(r'^<<<<<<<.*?\n(.*?)^\|\|\|\|\|\|\|.*?\n(.*?)^=======\n(.*?)^>>>>>>>',m,re.S|re.M)
    why=[w for w in(cells(*h) for h in hunks) if w];n+=1;ok+=not why and bool(hunks);alone+=not why and bool(hunks) and others==1
    print(u,d,'conflicts',len(hunks),'-',why or ('settled' if hunks else 'no conflict made again'),'; paths it stopped on',others)
print(f'{n} stops, {ok} settled by the rule, {alone} of them stopped on nothing else')
