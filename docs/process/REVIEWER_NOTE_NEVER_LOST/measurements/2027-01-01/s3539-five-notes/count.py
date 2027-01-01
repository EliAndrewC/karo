# counts validation batches whose ejected changes were filed as more than one repair, and across how many features
import json,collections
b=collections.defaultdict(list); tot=0
for l in open('/karo/.git/karo-lane/repairs.jsonl'):
    r=json.loads(l)
    if r.get('batch','').startswith('lane-') and r.get('ejected'):
        b[r['batch']].append(r); tot+=1
print('validation repairs with ejected changes',tot,'in batches',len(b))
m={k:v for k,v in b.items() if len(v)>1}
mf={k:v for k,v in m.items() if len({x['feature'] for x in v})>1}
print('batches with >1 repair',len(m),'repairs',sum(map(len,m.values())),'; across features',len(mf))
su=0
for k,v in mf.items():
    s=[set(x.get('units') or []) for x in v]
    shared=any(s[i]&s[j] for i in range(len(s)) for j in range(i))
    su+=shared
    print(k,v[0]['utc'],[(x['repair'],x['feature'],x['why'],len(x['ejected'])) for x in v],'SHARED UNIT' if shared else '')
print('sharing a unit',su)
if b: print('last',max(x['utc'] for v in b.values() for x in v))
print('repairs of one batch and ONE feature',sum(1 for v in m.values() if len({x['feature'] for x in v})<len(v)))
