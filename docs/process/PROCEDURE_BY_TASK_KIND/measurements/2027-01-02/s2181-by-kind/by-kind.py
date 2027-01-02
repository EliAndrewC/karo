# finds out what a finished task takes by its kind and by its first type: median minutes, tokens, turns, and the share of the plan review
import json,glob,re,statistics as s,collections
lab={}
for f in glob.glob('specs/*/standalone-tasks/S*.md')+glob.glob('specs/*/features/*/tasks/**/F*.md',recursive=True):
    t=open(f).read(2500); i=re.search(r'^id: (\S+)',t,re.M)
    if not i: continue
    k=re.search(r'^kind: (\S+)',t,re.M); y=re.search(r'^type: (.+)',t,re.M)
    o=re.search(r'^origin: (?:recent|unfinished) (\S+)',t,re.M)
    lab[i[1]]=(k[1].split('/')[0] if k else '-', y[1].split(',')[0].strip() if y else '-')
last={}
for l in open('/karo/.git/karo-events/usage/usage.jsonl'):
    r=json.loads(l)
    if r.get('after') or not isinstance(r.get('minutes'),dict) or not isinstance(r['tokens'],dict) or len(r.get('tasks',[]))!=1: continue
    if r['utc']<'2026-12-26': continue
    t=r['tasks'][0]; f=r['feature']
    if f!='standalone': t='F%s.%s'%(f.split('-')[0],t)
    last[t]=r
cats=collections.Counter()
for r in last.values():
    for c,v in r['minutes']['by'].items():
        if isinstance(v,(int,float)): cats[c]+=v
print(len(last)); [print(round(v),c) for c,v in cats.most_common(45)]
num=lambda v:isinstance(v,(int,float))
for ix in (0,1):
    g=collections.defaultdict(list)
    for t,r in last.items():
        if t in lab: g[lab[t][ix]].append(r)
    for k,v in sorted(g.items(),key=lambda x:-len(x[1])):
        w=[sum(x for c,x in r['minutes']['by'].items() if num(x) and not c.startswith('idle')) for r in v]
        T=[r['tokens']['total']/1e6 for r in v if num(r['tokens'].get('total'))]
        rev=sum(x for r in v for c,x in r['minutes']['by'].items() if num(x) and c.startswith('plan review'))
        print(f"{k:18} n={len(v):4} min median {s.median(w):5.1f} tokens median {s.median(T):5.1f}M turns {s.median([r['turns'] for r in v if num(r['turns'])]):.0f} review share {100*rev/sum(w):.1f}% reviewed {100*sum(any(c.startswith('plan review: agents') for c in r['minutes']['by']) for r in v)/len(v):.0f}%")
