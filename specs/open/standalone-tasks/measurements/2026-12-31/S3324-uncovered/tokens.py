# Sums the tokens of the two builders of this task between the marks of their steps.
import json,sys,datetime
marks=[('coverage run and reading',1798748900-99999),('small crates (9) and checkpoint, measure_lane, tree, cohort',1798749652),('text and git_seam, reader fix',1798749831),('places, land_base',1798750671),('core',1798751256),('handoff',1798752761)]
seen={}
for l in open(sys.argv[1]):
    try:d=json.loads(l)
    except: continue
    m=d.get('message') or {}
    if d.get('type')!='assistant' or not m.get('usage'): continue
    t=datetime.datetime.fromisoformat(d['timestamp'].replace('Z','+00:00')).timestamp()
    seen[m['id']]=(t,m['usage'],m.get('model'))
out={}
for t,u,mo in seen.values():
    k=[n for n,s in marks if t>=s][-1]
    r=out.setdefault(k,[0,0,0,0,0,t,t])
    r[0]+=1;r[1]+=u.get('input_tokens',0);r[2]+=u.get('cache_creation_input_tokens',0);r[3]+=u.get('cache_read_input_tokens',0);r[4]+=u.get('output_tokens',0);r[5]=min(r[5],t);r[6]=max(r[6],t)
print('step turns input cache_write cache_read output minutes',mo)
for k,r in out.items(): print(k,r[:5],round((r[6]-r[5])/60,1))
