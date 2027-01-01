# sorts the further attempts that listed every case and were tried again by what the next attempt met
import re,subprocess,glob,os,collections,json
R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
T=re.compile(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)|\bS\d+[a-z]?\b")
def tasks(t):
    o=[]
    for m in T.finditer(t): o+=[f"{m[1]} {x}" for x in m[2].split(', ')] if m[1] else [m[0]]
    return list(dict.fromkeys(o))
REP=re.compile(r"a further attempt after (.+?),? not enough because (.{1,420})")
CNT=re.compile(r"\bevery case: (\d+) found by (.+?), (\d+) mended(?:, (\d+) filed as (.{0,40}?\b[ST]\d+))?(.{0,200})",re.I)
head={}
for f in glob.glob(R+'/specs/*/standalone-tasks/*.md')+glob.glob(R+'/specs/*/features/*/tasks/**/*.md',recursive=True):
    b=re.sub(r'^F(\d+)\.',r'\1 ',os.path.basename(f)[:-3])
    m=re.search(r'/(\d{3})-[^/]*/tasks/.*?(T\d+\w?)\.md$',f)
    if m: b=f'{m[1]} {m[2]}'
    head[b]=open(f).read()
after=collections.defaultdict(list)
for f in glob.glob(R+'/docs/process/*/history.md')+glob.glob(R+'/docs/process/*/history/*.md'):
    for e in open(f).read().split('\n## ')[1:]:
        own=tasks(e.splitlines()[0]); flat=' '.join(e.split())
        for m in REP.finditer(flat):
            if m[2].startswith('left by plan'): continue
            t=tasks(m[1])
            for x in t:
                for o in own: after[x].append((o,m[2].split(' - **')[0],len(t)))
rows=[]
PC=subprocess.run(['make','process-changes'],cwd=R,capture_output=True,text=True).stdout
for l in PC.splitlines():
    if l.startswith('## Repeats'): break
    if l.startswith('| ') and not l.startswith('| change'):
        t=l.split('|')[1].strip(); h=head.get(t,'')
        if not h: continue
        i=h.find('Questions: Process change'); q=re.search(r'\n3\. \*\*.*?\n(.*?)(?=\n4\. \*\*|\Z)',h[i:],re.S) if i>=0 else None
        if not q: continue
        a=' '.join(q[1].split()); m=CNT.search(a)
        if m: rows.append((t,m,a))
print('listed',len(rows)); k=collections.Counter(); out=[]
for t,m,a in rows:
    for_ = after.get(t,[])
    nx={o:(w,n) for o,w,n in for_ if o!=t}
    filed=tasks(m[5] or '')+tasks(m[6]) if m[4] else []
    allf=[x for x in tasks(head[t])]
    z=(m[4] is not None and int(m[4])>0)
    if not nx: k['not again',z]+=1; continue
    k['again',z]+=1
    k['own only' if not nx else 'next is the filed one' if any(o in filed for o in nx) else 'next named in its page' if any(o in allf for o in nx) else 'unforeseen']+=1
    k['first reason',collections.Counter(w[:18] for w,n in nx.values()).most_common(1)[0][0]]+=1
    out.append((t,m[0][:260],{o:(w[:330],n) for o,(w,n) in nx.items()},[o for o in nx if o in filed]))
for a in k.items(): print(a)
