#!/usr/bin/env python3
# for the first real run: how many flagged lines and how much of their loss stand at several bars, and the lines above the chosen one
import json
rows=[json.loads(l) for l in open('/karo/.git/karo-lane/process-review.jsonl')]
of=[r for r in rows if r['run']=='2026-12-31T23:54:19Z']
T=of[0]['total']; items=of[0]['items']; ans={}
for r in of: ans.update(r.get('answers') or {})
L=sum(i['loss_s'] for i in items); print('total',T,'flags',len(items),'loss',L)
for b in (.0002,.0005,.001,.0015,.002,.005):
    k=[i for i in items if i['loss_s']>=b*T]
    print(b,round(b*T),len(k),'wrong',sum(ans[i['id']].startswith('WRONG') for i in k),'loss kept',round(sum(i['loss_s'] for i in k)/L*100,1))
