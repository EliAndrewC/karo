import json,collections,bisect,datetime as dt
T=lambda s: dt.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=json.load(open('/home/agent/.claude/jobs/dee7e504/tmp/prom.json')); q=lambda v,p: round(sorted(v)[min(len(v)-1,int(len(v)*p))],1) if v else None
P=sorted(p for r in rows for p in r['prom']); G=[r for r in rows if r['red']]
ot={};ev=collections.defaultdict(list)
for l in open('/karo/.git/karo-lane/lane.jsonl',errors='replace'):
    try:r=json.loads(l)
    except:continue
    i=str(r.get('id') or r.get('batch') or '')
    if r.get('utc','')>='2026-12-16' and i.startswith('check-'): ev[i].append(r)
def kind(r):
    if r['ej']: return 'searched, ejected' if r['nr']>=2 else 'ejected, 0-1 more runs'
    return 'nothing ejected, searched' if r['nr']>=2 else 'nothing ejected, 0-1 more runs'
for k in sorted({kind(r) for r in G}):
    g=[r for r in G if kind(r)==k]; d=[(P[bisect.bisect(P,r['t1'])]-r['t1'])/60 for r in g if bisect.bisect(P,r['t1'])<len(P)]; w=[(r['end']-r['t1'])/60 for r in g]
    print(k,len(g),'| changes',q([r['n'] for r in g],.5),'| to the end of handling',q(w,.5),q(w,.9),'sum h',round(sum(w)/60,1),'| to next promotion',q(d,.5),q(d,.9),'sum h',round(sum(d)/60,1))
c=collections.Counter(); ex={}
for r in G:
    if r['ej']: continue
    s=tuple(sorted({e['event'] for e in ev[r['id']]}-{'snapshot','run','owed','attribute','backup-push','red-units'})); c[s]+=1; ex.setdefault(s,r['id'])
print('nothing ejected, what followed:'); [print('  ',n,s,ex[s]) for s,n in c.most_common(10)]
o=collections.Counter(); 
import re
for r in G:
    if r['ej']: continue
    for e in ev[r['id']]:
        if e['event']=='owed': o[(e.get('why'),re.sub(r'[0-9a-f]{8,}|\d+','#',e.get('line') or '')[60:230])]+=1
for k,n in o.most_common(9): print('  owed',n,k)
e=[(x.get('why'),bool(x.get('on_top')),bool(x.get('reopened'))) for r in G for x in r['ej']]; print('ejections (why, fixed on top not reverted, others reopened)',collections.Counter(e).most_common())
# a repair that went red again
rep=collections.Counter(x.get('repair') for r in G for x in r['ej']); print('repairs ejected again',sum(v>1 for v in rep.values()),'of',len(rep))
# two causes in one batch
print('two or more ejected',sum(len(r['ej'])>1 for r in G)); print('time red, share of clock:',round(sum((P[bisect.bisect(P,r['t1'])]-r['t1'])/3600 for r in G if bisect.bisect(P,r['t1'])<len(P)),1),'h, overlaps not taken out')
