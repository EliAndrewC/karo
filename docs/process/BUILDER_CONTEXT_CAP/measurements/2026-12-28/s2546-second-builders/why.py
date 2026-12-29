# S2546: why a task's second and later builders were started, and what those after a stop at the cap read again. Read-only.
# usage: why.py <runs.jsonl of ../../../../TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/split.py>
import sys
import json,re,collections as C,statistics as st
# One run a transcript: the move of 2026-12-29 left some in two project folders, and a run was then its own successor (S2954).
A=list({r['f'].split('/projects/')[-1].split('/',1)[-1]:r for r in map(json.loads,open(sys.argv[1]))}.values())
B=sorted([r for r in A if r['who']=='builder' and r['task']],key=lambda r:r['t0'])
P=re.compile(r'(?:rust|scripts|docs|\.claude|specs)/[\w./-]+\.\w+')
def files(r):
    out=C.Counter()
    for s in r['seq']:
        for t in s[4]:
            if t[1] in('Read','Bash'):
                ps=set(P.findall(t[2]))
                for p in ps: out[p]+=t[3]/max(1,len(ps))
    return out
def edits(r): return [i for i,s in enumerate(r['seq']) if any(t[0]=='editing' for t in s[4])]
prev={};g=C.defaultdict(list)
for r in B:
    k=tuple(r['task'][:2]);p=prev.get(k);prev[k]=r
    if not p: continue
    peak=max(s[1] for s in p['seq']);l=p['last']
    c=('repair of a red batch' if 'REPAIR r' in r['first'] else 'closing half' if r['task'][2]=='closing-half' and p['task'][2]=='build-half' else
       'light tree turned back' if re.search(r'refs/(?:l7r|karo)/keep/\S*light|light tree',l) else 'waited, nothing built' if 'stopped before building' in l else
       'context cap' if peak>=295000 and 'handed in: ' not in l else 'handed in, briefed again' if 'handed in: ' in l else 'ended mid-work, peak under cap')
    g[c].append((p,r))
for c,x in sorted(g.items(),key=lambda q:-sum(r['price'] for _,r in q[1])):
    print(f"{c}: {len(x)} runs, {sum(r['price'] for _,r in x)/1e6:.1f} M, middle {st.median(r['price'] for _,r in x)/1e3:.0f} k")
    if len(x)<9: print('   ',[p['task'][1] for p,_ in x])
x=g['context cap']
e=lambda r:next((i for i,s in enumerate(r['seq']) if any(t[0]=='editing' for t in s[4])),r['n']-1)
print('successors of the cap: calls before the first edit, middle',st.median(e(r) for _,r in x),', price till then',sum(sum(s[3] for s in r['seq'][:e(r)]) for _,r in x)/1e6,'M')
RULE=re.compile(r'docs/instructions|/open/standalone-tasks/S\d+\.md|builder-report')
# What a successor's calls print of what the builder before it had read, each call counted once, its whole output (an upper bound). `barred`
# is what the brief says not to do: the diff with no path, and a file read again that this builder never edits. The rest the brief asks for:
# `git diff --stat`, `git status`, and a diff or a read of a file it goes on to change (S2954).
GIT=re.compile(r'git (?:-C \S+ )?(diff|status)([^;&\n]*)')
def diff(c):
    k=set()
    for m in GIT.finditer(c):
        a=m[2]
        k.add('stat' if m[1]=='status' or re.search(r'--(short|num)?stat|--name|--diff-filter|--check|\| *(wc|grep -c)',a) else
              'to a file' if re.search(r'>\s*/',a.split('|')[0]) else 'diff by path' if re.search(r' -- |\w/\w|\.\w+( |$)',a) else 'whole diff')
    return next((x for x in('whole diff','diff by path','to a file','stat') if x in k),None)
def names(t): return {x for x in P.findall(t[2]) if not RULE.search(x)} if t[1] in('Read','Bash') and t[0]!='editing' and not re.search(r'\bmake ',t[2]) else set()
tot=C.Counter()
for p,r in x:
    seen={f for s in p['seq'] for t in s[4] for f in names(t)}
    own={f for s in r['seq'] for t in s[4] if t[0]=='editing' for f in P.findall(t[2])}
    for i,s in enumerate(r['seq']):
        for t in s[4]:
            v=t[3]/3.3*(2+.05*(r['n']-i)); d=diff(t[2]); ps=names(t)
            if d: tot[d]+=v; continue
            for f in ps&seen: tot['file again, edited by it' if f in own else 'file again, not edited by it']+=v/len(ps)
T=sum(r['price'] for _,r in x)
for k,v in tot.most_common(): print(f'  {k}: {v/1e6:.2f} M, {100*v/T:.1f}%')
v=tot['whole diff']+tot['file again, not edited by it']
print(f'barred by the brief: {v/1e6:.2f} M of {T/1e6:.1f} M, {100*v/T:.1f}%')
print('told not to read again by their brief:',sum('Do not read again' in r['first'] for _,r in x),'of',len(x))
