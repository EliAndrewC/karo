# finds how many finished process changes were tried again, by landing day and how soon, and sorts the retries by why the one before fell short
import re,subprocess,glob,os,collections,datetime
R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
def sh(*a): return subprocess.run(a,cwd=R,capture_output=True,text=True).stdout
T=re.compile(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)|\bS\d+[a-z]?\b")
def tasks(t):
    o=[]
    for m in T.finditer(t):
        o+= [f"{m[1]} {x}" for x in m[2].split(', ')] if m[1] else [m[0]]
    return list(dict.fromkeys(o))
REP=re.compile(r"a further attempt after (.+?),? not enough because (.{1,300})")
pc=subprocess.run(['make','process-changes'],cwd=R,capture_output=True,text=True).stdout
ch=[l.split('|')[1].strip() for l in pc.split('## Repeats')[0].splitlines() if l.startswith('| ') and not l.startswith('| change')]
chs=set(ch)
date={}
# the landed time of a task: the time its closed file was first added
cur=None
for l in sh('git','log','--format=@%ct','--name-only','--diff-filter=AR','--','specs/closed').splitlines():
    if l.startswith('@'): cur=int(l[1:]); continue
    b=os.path.basename(l)[:-3]
    if l.endswith('.md'):
        b=re.sub(r'^F(\d+)\.',r'\1 ',b); date[b]=cur
        m=re.match(r'specs/closed/features/(\d+)-.*/(T\d+\w?)\.md$',l)
        if m: date[f'{m[1]} {m[2]}']=cur
head={}
for f in glob.glob(R+'/specs/*/standalone-tasks/*.md')+glob.glob(R+'/specs/*/features/*/tasks/**/*.md',recursive=True):
    b=re.sub(r'^F(\d+)\.',r'\1 ',os.path.basename(f)[:-3]); head[b]=open(f).read()
after=collections.defaultdict(list); n_named=[]; ents=0
for f in glob.glob(R+'/docs/process/*/history.md')+glob.glob(R+'/docs/process/*/history/*.md'):
    for e in open(f).read().split('\n## ')[1:]:
        own=tasks(e.splitlines()[0]); flat=' '.join(e.split())
        for m in REP.finditer(flat):
            t=tasks(m[1]); ents+=1; n_named.append(len(t))
            for i,x in enumerate(t):
                for o in own: after[x].append((o,m[2],len(t),max(t,key=lambda q:date.get(q,0))==x))
print('entries',ents,'named per entry',collections.Counter(n_named).most_common(12))
ag=[c for c in ch if after.get(c)]
print('changes',len(ch),'again',len(ag),'undated',sum(c not in date for c in ch))
def first(c,latest=False):
    d=[(date[o],o) for o,_,_,l in after.get(c,[]) if o in date and (l or not latest) and o!=c]
    return min(d) if d else None
for latest in (False,True):
    k=collections.defaultdict(lambda:[0,0,0,0,0])
    for c in ch:
        if c not in date: continue
        d=datetime.datetime.utcfromtimestamp(date[c]).strftime('%m-%d'); r=k[d]; r[0]+=1
        f=first(c,latest)
        if f:
            h=(f[0]-date[c])/3600
            r[4]+=1
            for i,l in enumerate((24,48,96)): r[1+i]+= 0<=h<=l
    print('latest only' if latest else 'any named'); 
    for d in sorted(k): r=k[d]; print(d,r[0],*(f'{100*x/r[0]:.0f}%' for x in r[1:]))
who=collections.Counter()
for c in ag:
    f=first(c)
    if not f: who['?']+=1; continue
    h=head.get(f[1],'')
    w='look' if re.search(r'^watch: look|did not do all it was for',h[:3000],re.M) else 'watch other' if re.search(r'^watch:',h[:3000],re.M) else 'same task' if f[1]==c else 'GM quoted' if re.search(r'The GM',h[:6000]) else 'other'
    who[w]+=1
print(who)
import random
rows=[]
for f in sorted(glob.glob(R+'/docs/process/*/history.md')+glob.glob(R+'/docs/process/*/history/*.md')):
    for e in open(f).read().split('\n## ')[1:]:
        flat=' '.join(e.split()); own=tasks(e.splitlines()[0])
        for m in re.finditer(r"a further attempt after (.+?),? not enough because (.{1,420})",flat):
            if set(tasks(m[1]))&chs:
                c=re.search(r"\*\*The cause\*\*:? ?(.{1,260})",flat)
                rows.append((own,m[1][:80],m[2],c[1] if c else '-'))
plan=re.compile(r"left the rest|by plan|moved (other|map|code|checks|it)|left (the|those|these|its|which|\d+)?.{0,40}(for|to) (this|a later|later|T\d|S\d)|each moved|left standing|stopped by plan|F532\.T24|kept the search",re.I)
case=re.compile(r"\balone\b|\bonly\b|\bone (case|site|place|form|way|of|cause|kind|reading|step|branch)|\bleft\b|others? (were|was)|missed|passed over|did not (read|see|count|cover|ask|know|reach)|not (the|one) (rest|other)|knew|elsewhere|stop(s|ped)? at|the rest\b",re.I)
k=collections.Counter(); of=collections.defaultdict(set); ex=collections.defaultdict(list)
R7=["a plain bug","the rule was too loose","nothing enforced the rule","the wrong checklist","a question was missing","a reviewer did not see it"]
for own,af,why,c in rows:
    w=why.split(' - **')[0][:330]
    word=next((r for r in R7 if re.match(r'(because )?(of )?'+r,w)),'other')
    cls='planned piece' if plan.search(w) else 'cases left' if case.search(w) else 'neither'
    k[word,cls]+=1; ex[word,cls].append((own,w))
    for t in tasks(af): 
        if t in chs: of[t].add((word,cls))
for a in sorted(k): print(a,k[a])
n=collections.Counter()
for t,s in of.items():
    c={x[1] for x in s}
    n['cases left' if 'cases left' in c else 'planned piece' if c=={'planned piece'} else 'neither']+=1
print(len(of),n)
import random; random.seed(7)
for key in [('other','cases left'),('other','planned piece'),('other','neither')]:
    print('##',key)
    for o,w in random.sample(ex[key],min(14,len(ex[key]))): print('-',o,w[:230])
# what the check would have met: a retry whose reason is a case left, tried again later by an entry whose reason is a case left too
print('#### PAST')
first={}
for own,af,why,c in rows:
    w=why.split(' - **')[0][:330]
    for o in own: first[o]=('case' if case.search(w) and not plan.search(w) else 'plan' if plan.search(w) else 'no',w)
asked=[o for o in first if first[o][0]=='case' and o in date]
again={}
for own,af,why,c in rows:
    for t in tasks(af):
        if t in asked and t not in own: again.setdefault(t,[]).append((own,why.split(' - **')[0][:260]))
print('retries for a case left',len(asked),'tried again',len(again))
random.seed(5)
for t in random.sample(sorted(again),20): print('*',t,':',first[t][1][:170],'\n    AGAIN',again[t][0])
