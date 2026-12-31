# Applies the mended reader's rule to the first run's saved reports and writes the true list of unreached lines.
import re,os,glob,collections
R='/karo/.worktrees/b2/'
listed={}
for l in open('/tmp/standalone-s3324-list.txt').read().split('\nOTHER')[0].splitlines():
    m=re.match(r'  (\S+) \(\d+\): (.*)',l)
    if m: listed[m.group(1)]={int(x) for x in m.group(2).split(',')}
def crate(p):
    d=os.path.dirname(p)
    while d and not os.path.exists(R+d+'/Cargo.toml'): d=os.path.dirname(d)
    return d
by=collections.defaultdict(set)
for p in listed: by[crate(p)].add(p)
true={}
for c,mine in by.items():
    f='/ext/builds/b2/cover-joined/lcov-'+c[5:].replace('/','-')+'.info'
    if c.endswith(('shared/text','shared/git_seam')) or not os.path.exists(f):
        for p in mine: true[p]=set(listed[p])
        continue
    p=None;st={};da=collections.defaultdict(set);calls={}
    for line in open(f):
        line=line.rstrip('\n')
        if line.startswith('SF:'): p=line[3:].split(R)[-1];st={}
        elif line.startswith('FN:'): a,n=line[3:].split(',',1);st[n]=int(a)
        elif line.startswith('FNDA:'):
            n_,name=line[5:].split(',',1)
            if name in st:
                k=(p,st[name],re.sub(r'Cs[0-9A-Za-z]+_|17h[0-9a-f]{16}E','',name)); calls[k]=max(calls.get(k,0),int(n_))
        elif line.startswith('DA:'):
            a,n=line[3:].split(',')[:2]
            if n=='0': da[p].add(int(a))
    live=collections.defaultdict(list)
    for (q,l,n),v in calls.items():
        if v: live[(q,l)].append(n)
    stems=[]
    for (q,l,n) in calls:
        m=re.search(r'p+E',n)
        if m and any(o.startswith(n[:m.start()]) for o in live[(q,l)]): stems.append((q,l,n[:m.start()]))
    for (q,l,n),v in calls.items():
        if not v and not any(a==q and b==l and n.startswith(st_) for a,b,st_ in stems): da[q].add(l)
    for p in mine:
        if da[p]: true[p]=da[p]
tot=sum(map(len,true.values()))
crates=collections.defaultdict(int)
for p,v in true.items(): crates[crate(p)]+=len(v)
print(tot,len(true),len(crates))
with open('/tmp/standalone-s3324-true.txt','w') as o:
    for c,n in sorted(crates.items(),key=lambda kv:kv[1]):
        o.write(f'## {c} {n}\n')
        for p in sorted(x for x in true if crate(x)==c): o.write(f"  {p} ({len(true[p])}): {', '.join(map(str,sorted(true[p])))}\n")
