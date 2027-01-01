# for each fault mended on develop since 2026-12-28, which reviewed task of 2026-12-27 or later wrote the lines the mend took away
import sys,re,json,subprocess,collections
from concurrent.futures import ThreadPoolExecutor
exec(open('/tmp/standalone-s3426-frame.py').read().split("if __name__")[0])
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace').stdout
sha2={v[0]:k for k,v in land.items()}
commits=[l.split(' ',1) for l in log.splitlines()]
full={}
for l in g('log','--since=2026-12-27','--format=%H %s','develop').splitlines():
    h,s=l.split(' ',1); ts=re.findall(r'\bS\d+\b|\b\d{3} T\d+\b',s.split(':')[0]); full[h]=(ts,s)
faults={}
for f in glob.glob(R+'specs/**/*.md',recursive=True):
    b=os.path.basename(f)
    if not re.match(r'(S\d+|F\d{3}\.T\d+)\.md$',b): continue
    x=open(f).read().split('\n---\n')[0]
    if 'bugfix: yes' in x or 'regresses:' in x:
        faults[b[:-3].replace('F','').replace('.',' ')]=(re.search(r'^title: (.*)',x,re.M) or [0,''])[1]
jobs=[(h,t) for h,(ts,s) in full.items() for t in ts[:1] if t in faults]
print('fault mends landed',len(jobs),'faults on file',len(faults))
def one(j):
    h,t=j; c=collections.Counter()
    d=g('diff','-U0','--no-renames',h+'^',h,'--','rust','scripts','Makefile','.claude','.settings','tests')
    f=None; n=0
    for l in d.splitlines():
        if l.startswith('--- '): f=l[6:] if l[4]=='a' else None
        m=re.match(r'@@ -(\d+)(?:,(\d+))? ',l)
        if m and f and not f.endswith(('refs.json','.jsonl')) and 'tests' not in f:
            k=int(m[2] or 1); a=int(m[1])
            if not k: continue
            n+=1
            if n>25: break
            for q in g('blame','-w','-s','-l',f'-L{a},+{k}',h+'^','--',f).splitlines():
                o=full.get(q.split(' ')[0].lstrip('^'))
                if o:
                    for u in o[0][:1]: c[u]+=1
    return h,t,c
with ThreadPoolExecutor(4) as p: res=list(p.map(one,jobs))
pairs=[]
for h,t,c in res:
    for o,n in c.most_common(4):
        if o!=t and o in rev and o in land:
            pairs.append((t,o,n,h[:10])); print(t,'<-',o,n,'lines',land[o][1],[r[:2] for r in rev[o]],'|',faults[t][:150])
json.dump(pairs,open('/tmp/standalone-s3426-pairs.json','w'))
print(len(pairs))
