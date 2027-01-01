# splits the changes tried again into those whose next task the earlier page had named as its own rest, and the others, before and after S2188
import re,subprocess,json,collections,runpy,io,contextlib,os
with contextlib.redirect_stdout(io.StringIO()): g=runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)),'left.py'))
R,head,after,tasks,CNT=[g[k] for k in('R','head','after','tasks','CNT')]
def sh(*a): return subprocess.run(a,cwd=R,capture_output=True,text=True).stdout
date={};cur=None
for l in sh('git','log','--format=@%ct','--name-only','--diff-filter=AR','--','specs/closed').splitlines():
    if l.startswith('@'): cur=int(l[1:]);continue
    m=re.search(r'features/(\d{3})-.*?(T\d+\w?)\.md$',l); b=f'{m[1]} {m[2]}' if m else os.path.basename(l)[:-3]
    date.setdefault(b,cur)
def named(t,o):
    p=head.get(t,'')
    if o in tasks(p): return True
    a,b=(t.split()+[''])[:2],o.split()
    return len(b)==2 and a[0]==b[0] and re.search(r'(?<![\w.])'+b[1]+r'\b',p) is not None
L=int(sh('git','log','-1','--format=%ct','4bc7e56a6fc'))
now=max(date.values())
ch=[l.split('|')[1].strip() for l in g['PC'].split('## Repeats')[0].splitlines() if l.startswith('| ') and not l.startswith('| change')]
listed={t for t,m,a in g['rows']}
called={o for v in after.values() for o,_,_ in v}
def tab(name,S,win=None):
    n=len(S);ag=un=0
    for t in S:
        nx=[o for o,_,_ in after.get(t,[]) if o!=t and (win is None or o in date and t in date and date[o]-date[t]<=win*3600)]
        ag+=bool(nx); un+=any(not named(t,o) for o in nx)
    print(f'{name}: {n}, again {ag} {100*ag/max(n,1):.1f}%, by a task its page did not name {un} {100*un/max(n,1):.1f}%')
bef=[t for t in ch if t in called and t in date and date[t]<L]
aft=[t for t in listed if date.get(t,0)>=L]
tab('further attempts before S2188',bef); tab('listed since',aft)
for w in(6,12,24):
    tab(f'before, within {w} h',bef,w); tab(f'since, old enough, within {w} h',[t for t in aft if now-date[t]>=w*3600],w)
k=collections.defaultdict(lambda:[0,0])
for t,m,a in g['rows']:
    nx=[o for o,_,_ in after.get(t,[]) if o!=t]; un=any(not named(t,o) for o in nx)
    n,me=int(m[1]),int(m[3]); s=m[2]
    for key in ('all mended' if n==me else 'some filed', 'n<=3' if n<=3 else 'n 4-9' if n<10 else 'n>=10','git grep' if 'grep' in s else 'make' if '`make' in s else 'reading' if re.search('read',s) else 'other search','grep, all mended, n<=5' if 'grep' in s and n==me and n<=5 else 'rest'):
        k[key][0]+=1;k[key][1]+=un
for a,(x,y) in k.items(): print(a,x,y,f'{100*y/x:.0f}%')
