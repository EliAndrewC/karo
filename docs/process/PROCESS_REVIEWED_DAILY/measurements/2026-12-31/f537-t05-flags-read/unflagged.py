# The twenty steps without a flag that took the most time on the last three kept days, with their usual time and estimate
import json,collections
fl={json.loads(l[5:])['step'] for l in open('/tmp/537-t05-text.txt') if l.startswith('FLAG ')}
E={r['step']:r for r in json.load(open('/karo/.worktrees/light1/.settings/step-estimates.json'))}
t=collections.defaultdict(list)
for l in open('/karo/.git/karo-lane/step-times.jsonl'):
    d=json.loads(l)
    if d.get('day','')>='2026-12-28' and 'step' in d: t[d['step']].append(d)
tot=sum(d['total'] for v in t.values() for d in v if d['day']=='2026-12-30')
c=[(s,v) for s,v in t.items() if s not in fl and any(d['day']=='2026-12-30' for d in v)]
print('all steps on 12-30',tot)
for s,v in sorted(c,key=lambda k:-sum(d['total'] for d in k[1]))[:20]:
    e=E.get(s,{});v={(d['day']):d for d in v}
    print(s,'| total',round(sum(d['total'] for d in v.values())),'|',[(d['day'][5:],d['runs'],d['judged'],d['median'],d['p90'],d.get('load')) for d in v.values()],'|',e.get('size'),e.get('per'),'|',e.get('reason','')[:260])
