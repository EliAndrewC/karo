# S2606: the small changes to tooling of S2596's trial, a line a task: price, lines changed, minutes to hand-in and to staging; then the two
# arms compared alike: without second builders, at like sizes, and by effort. Read-only. It runs S2596's read.py on the live logs.
# usage, from the root of a tree: arms.py [read]   read: read.py's own output on the live logs, and nothing else
import re,sys,io,contextlib,subprocess,statistics as st,random,math,collections as C,glob
src=open('docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2596-small-by-turns/read.py').read()
for old,new in (('/diagram/.git/','/karo/.git/'),('l7r-lane','karo-lane'),('l7r-events','karo-events')): src=src.replace(old,new)
sys.argv,own=['x'],sys.argv[1:]; g={}
if own: exec(src,g); sys.exit()
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
arm,price,done,runs=g['arm'],g['price'],g['done'],g['runs']; secs=g['secs']
first={}; staged={}
for d in g['lines']('karo-lane/lane.jsonl'):
    if d.get('move')=='run-dispatch' and '(repair' not in d['task']:
        f,_,t=d['task'].partition(' ')
        for x in t.split(','): first.setdefault((f,x),d['utc'])
size=C.Counter();of=[]; sha={}
for l in subprocess.run(['git','log','--no-merges','--numstat','--no-renames','--format=@%ct %h %s','--since=2026-12-28T18:00Z','staging','develop'],capture_output=True,text=True).stdout.split('\n'):
    if l.startswith('@'):
        m=re.match(r'@(\d+) (\w+) ((?:(?:532 |F?532\.)?[ST]\d+[, ]*)+):',l); of=[]
        if m:
            for x in re.findall(r'[ST]\d+',m[3]):
                k=(('532' if x[0]=='T' else 'standalone'),x); of.append(k); staged[k]=min(int(m[1]),staged.get(k,9e12)); sha.setdefault(k,[]).append(m[2])
    elif of and '\t' in l:
        a,r,p=l.split('\t')
        if a=='-' or p.startswith(('specs/','docs/generated')): continue
        for k in of: size[k]+=int(a)+int(r)
A={}
for a in ('sonnet','session'):
    ks=[k for k in arm if arm[k]==a and k in done and price[k]>0]; A[a]=ks
    print('\n'+a,len(ks))
    for k in ks: print(' ',k[1],g['effort'][k],f"{price[k]/1e3:.0f}k",'lines',size[k],'runs',runs[k],'start-handin %.0f'%((secs(done[k])-secs(first[k]))/60),'start-staging',('%.0f'%((staged[k]-secs(first[k]))/60) if k in staged else '-'),' '.join(sha.get(k,[])[:3]))
    print('  middle: lines',st.median([size[k] for k in ks if size[k]]),'staged',sum(k in staged for k in ks),'min hand-in %.1f'%st.median([(secs(done[k])-secs(first[k]))/60 for k in ks]),'staging %.1f'%st.median([(staged[k]-secs(first[k]))/60 for k in ks if k in staged]))
def cmp(n,x,y):
    if min(len(x),len(y))<4: print(n,len(x),len(y),'too few'); return
    r=random.Random(1);gm=st.geometric_mean;b=sorted(gm(r.choices(x,k=len(x)))/gm(r.choices(y,k=len(y)))-1 for _ in range(4000))
    print(n,len(x),len(y),f"{gm(x)/gm(y)-1:+.1%} [{b[100]:+.1%},{b[3899]:+.1%}]")
P=lambda a,f:[price[k] for k in A[a] if f(k)]
print()
cmp('no second builder',P('sonnet',lambda k:runs[k]<2),P('session',lambda k:runs[k]<2))
cmp('sonnet all, session low',P('sonnet',lambda k:1),P('session',lambda k:g['effort'][k]=='low'))
for lo,hi in ((1,100),(100,400),(400,99999)): cmp(f'lines {lo}..{hi}',P('sonnet',lambda k:lo<=size[k]<hi),P('session',lambda k:lo<=size[k]<hi))
cmp('no lines on staging',P('sonnet',lambda k:not size[k]),P('session',lambda k:not size[k]))
S=lambda a:[(staged[k]-secs(first[k]))/60 for k in A[a] if k in staged and staged[k]>secs(first[k])]
cmp('minutes start to staging',S('sonnet'),S('session'))
for a,m in (('sonnet','low'),('sonnet','medium'),('session','low')):
    ks=[k for k in A[a] if g['effort'][k]==m]
    print(a,m,len(ks),'finished; middle price %.0f k; reds'%(st.median([price[k]/1e3 for k in ks] or [0])),sum(g['ej'][k[1]]>0 for k in ks))
