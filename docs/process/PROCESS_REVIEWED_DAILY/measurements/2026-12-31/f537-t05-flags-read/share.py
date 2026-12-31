# For each step read by hand: how much of what its slow runs lose lies past the size its work was expected to take, by its flag's load
import json,collections,datetime
P=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
top={'under 0.1 s':.1,'some tenths':.7,'about 1 s':2,'some seconds':10,'tens of seconds':60,'minutes':600}
R={}
for l in open('/karo/.git/karo-lane/step-times.jsonl'):
    d=json.loads(l)
    if d.get('day','')>='2026-12-28': R[d['day'],d['step']]=d
E={r['step']:r for r in json.load(open('/karo/.worktrees/light1/.settings/step-estimates.json'))}
g=collections.defaultdict(list)
for l in open('/tmp/537-t05-lines.jsonl'):
    d=json.loads(l); g[f"{d.get('make') or d.get('src')}:{d['step']}"].append((d['t1'][:10],P(d['t1'])-P(d['t0'])))
for s,v in sorted(g.items()):
    e=E.get(s)
    if not e: print(s,'no estimate');continue
    T=top[e['size']];n=in_=o3=0;ls=over=0
    for day,x in v:
        r=R.get((day,s))
        if not r or not r['median'] or not r.get('load'): continue
        x/=r['load']
        if x<10*r['median']: continue
        n+=1;ls+=x-r['median'];in_+=x<=T;o3+=x>=3*T;over+=max(0,x-T)
    print(s,'|',e['size'],e['per'],'| slow',n,'inside size',in_,'3x size or more',o3,'| lost s a day',round(ls/3),'of it past the size',round(over/3))
