# Finds how long after develop moved the shared tools stood built from it, over the last three days of the lane's log.
import json,datetime as D
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
mv=[];rb=[];ex={}
for l in open('/karo/.git/karo-lane/lane.jsonl'):
    if '"event":"rebuil' not in l and '"event":"promoted"' not in l: continue
    d=json.loads(l)
    if d['utc']<'2026-12-29T19': continue
    ex[d['event']]=l[:300]
    (mv if d['event']=='promoted' else rb if d['event']=='rebuilt' else []).append(P(d['utc']))
print(ex); rb.sort(); lag=sorted(min((r-m for r in rb if r>=m),default=1e9)/60 for m in mv)
print(len(mv),'promotions; minutes to the next rebuilt: median %.1f, nine in ten %.1f, longest %.1f'%(lag[len(lag)//2],lag[len(lag)*9//10],lag[-1]))
