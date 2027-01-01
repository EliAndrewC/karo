# How often a task with no rank was started in the way of a task of a feature ranked first that could start, or waited on work under way alone:
# python3 behind.py <start, ISO UTC>. Its last three lines are the figures of S3617's looks. Which features rank first, and which names the GM's
# words put first, are read as they stand now. Reads what apart.py (S958) reads, pool-features.txt and pool-named.json; writes nothing.
import contextlib,datetime,io,json,re,sys
from pathlib import Path
here=Path(__file__).resolve()
__file__=str(here.parents[2]/'2026-12-31/s958-held-apart/apart.py')
with contextlib.redirect_stdout(io.StringIO()): exec(Path(__file__).read_text().replace(r'/tasks/F\d+',r'/tasks/(?:closed/)?F\d+'))   # its tasks with their times and paths, a closed task of an open feature too
first={l.split()[0] for l in open(common+'/pool-features.txt') if re.match(r'\d+ first ',l)}
his={n['name'] for n in json.load(open(common+'/pool-named.json')) if n['words']}
head=lambda k:open(root+'/'+where[k]).read().split('\n---',1)[0]
field=lambda k,f:(re.search(r'^'+f+r': (.*)$',head(k),re.M) or [0,''])[1]
def name(w,k):
    w=w.strip().split(' ')[0]
    m=re.match(r'F(\d+)\.(T\d+)$',w)
    return m[1]+' '+m[2] if m else 'standalone '+w if w[:1]=='S' else k.split(' ')[0]+' '+w
added={}   # a task's file, by its name: when it was first added since the window's start, newest first in the log
at=None
for l in git('log','--since='+since,'--diff-filter=A','--no-renames','--format=@%ct','--name-only','--','specs').split('\n'):
    if l[:1]=='@': at=datetime.datetime.fromtimestamp(int(l[1:]),datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
    elif l: added[l.rsplit('/',1)[1]]=at
old=set(git('ls-tree','-r','--name-only',git('rev-list','-1','--before='+since,'HEAD').strip(),'--','specs').split('\n'))
old={f.rsplit('/',1)[-1] for f in old}
filed=lambda k:(lambda f:since if f in old else added.get(f,since))(where[k].rsplit('/',1)[1])
paths=lambda k:(T[k][2] or T[k][3])|T[k][8]
ranked=lambda k:k.split(' ')[0] in first
plain=lambda k:not ranked(k) and k not in his and not free(k)
behind=[];kept=set()
for f in filter(ranked,ks):
    waits=[name(w,f) for w in field(f,'waits-on').split(',') if w.strip()]
    # what it waits on was begun, or was in before the window
    ready=max([filed(f)]+[T[w][0] if w in T else since for w in waits])
    for w in filter(plain,ks):
        if not meet(paths(f),paths(w)): continue
        if ready<T[w][0]<T[f][0]: behind.append((f,w,T[w][0],T[w][1],T[f][0]))
        elif T[f][0]<T[w][0] and filed(w)<T[f][0]: kept.add(w)
for f,w,a,b,c in behind: print(f"{f} started {c}, behind {w} at work {a} to {b}")
mine=[f for f in ks if ranked(f)]
# the ranked task took its tree within 10 minutes of the other's end, so that one was the last thing in its way; a GUESS
late10=lambda b:0<=(datetime.datetime.fromisoformat(b[4][:19])-datetime.datetime.fromisoformat(b[3][:19])).total_seconds()<=600
last={b[1] for b in behind if late10(b)};all_={b[1] for b in behind}
print(f"tasks with no rank the rule would keep back: {len(all_)} of {sum(map(plain,ks))}; the last thing in a ranked one's way: {len(last)}, for {len({b[0] for b in behind if late10(b)})} ranked ones")
places=[r for r in rows if r['empty']>0]
late=[r for r in places if any(', of a feature ranked first' in h for h in r.get('held',[]))]
print(f"ranked tasks a task with no rank was started in the way of, in %: {100*len({b[0] for b in behind})/max(1,len(mine)):.1f} (of {len(mine)})")
print(f"empty places' lines that name a way kept clear, in %: {100*len(late)/max(1,len(places)):.1f} (of {len(places)})")
print(f"tasks with no rank that started after a ranked one they would have been in the way of: {len(kept)}")
