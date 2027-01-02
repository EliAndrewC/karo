# Run from the tree's root: python3 -I <this file>; it says, for every line of unreached.txt beside it, whether it stood in the list of 2026-12-31, and where it came from
import os,re,subprocess
B='9dd436a99f8'
R='./'
H='eb34105af98'
g=lambda *a:subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
owed={}
for l in open(R+'specs/open/features/538-coverage-overhaul/measurements/2026-12-31/still-owed/owed.txt'):
    m=re.match(r'  (\S+) \(\d+\): (.*)',l)
    if m: owed.setdefault(m[1],set()).update(int(x) for x in m[2].split(','))
print('listed',sum(map(len,owed.values())),'files',len(owed))
new={}
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'unreached.txt')):
    m=re.match(r'  (rust/\S+\.rs) \(\d+\): (.*)',l)
    if m: new[m[1]]=[int(x) for x in m[2].split(',')]
ren={}
for l in g('diff','-M30','--name-status',B,H,'--','rust').splitlines():
    p=l.split('\t')
    if p[0][0]=='R': ren[p[2]]=p[1]
tot=hit=0
owedtext={}
for f,s in owed.items():
    t=g('show',f'{B}:{f}').split('\n')
    for n in s:
        owedtext.setdefault(t[n-1].strip() if n<=len(t) else '?',[]).append(f'{f}:{n}')
for f,ns in sorted(new.items()):
    old=ren.get(f,f)
    cur=g('show',f'{H}:{f}').split('\n')
    d=g('diff','-U0','-M30',B,H,'--',old,f)
    hunks=[tuple(int(x) if x else 1 for x in m) for m in re.findall(r'^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',d,re.M)]
    for n in ns:
        off=0;o=n
        for a,b,c,e in hunks:
            if e and c<=n<c+e: o=None;break
            if n>=c+(e or 1): off=(a+b if b else a+1)-(c+e if e else c+1)
        if o: o=n+off
        tot+=1
        listed=bool(o and o in owed.get(old,()))
        hit+=listed
        bl=g('blame','-L',f'{n},{n}','--date=iso',H,'--',f)
        txt=cur[n-1].strip()
        same=[x for x in owedtext.get(txt,[]) if x.split(':')[0]==old or len(txt)>25][:3]
        print('LISTED' if listed else ('old-unlisted' if o else 'new'),f'{f}:{n}','was',o,bl[:11],re.search(r'20\d\d-\d\d-\d\d \d\d:\d\d',bl)[0],'|',txt[:80],'| sametext',same if not listed else '')
print('unreached now',tot,'of them listed',hit)
print('--- new lines whose change replaced a listed line')
for f,ns in sorted(new.items()):
    old=ren.get(f,f)
    if old not in owed: continue
    d=g('diff','-U0','-M30',B,H,'--',old,f)
    for m in re.findall(r'^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',d,re.M):
        a,b,c,e=[int(x) if x else 1 for x in m]
        h=[n for n in ns if c<=n<c+e]; l=sorted(x for x in owed[old] if a<=x<a+b)
        if h and l: print(f,'now',h,'replaced listed',l)
# control: where the listed lines are now
gone=kept=0
for old,s in owed.items():
    f={v:k for k,v in ren.items()}.get(old,old)
    d=g('diff','-U0','-M30',B,H,'--',old,f)
    ho=set()
    for m in re.findall(r'^@@ -(\d+)(?:,(\d+))? \+',d,re.M):
        a,b=[int(x) if x else 1 for x in m]; ho.update(range(a,a+b))
    gone+=len(s&ho); kept+=len(s-ho)
print('listed lines standing unchanged',kept,'changed, moved or deleted',gone)
