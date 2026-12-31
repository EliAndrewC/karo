import json
F='/home/agent/.claude/projects/-karo/dee7e504-e8dc-424a-812b-0370fcfbf1fd.jsonl'
rows=[];seen={};last=None
import glob
for f in [F]:
  for l in open(f):
    try:x=json.loads(l)
    except: continue
    if x.get('type')=='user' and x.get('isCompactSummary'): last=(x['timestamp'],len(json.dumps(x['message']['content'])))
    if x.get('type')!='assistant' or '"usage"' not in l or x['timestamp']<'2026-12-24T05:50': continue
    u=x['message']['usage']; seen[x['message']['id']]=(x['timestamp'],u.get('cache_read_input_tokens',0),u.get('cache_creation_input_tokens',0),u.get('output_tokens',0))
r=sorted(v for v in seen.values() if v[1]+v[2]>0)
print('turns',len(r),r[0][0],'last summary chars',last)
def cost(v): return .4e-6*v[1]+8e-6*v[2]+20e-6*v[3]
act=sum(map(cost,r)); print('actual $',round(act),'read',round(sum(.4e-6*v[1] for v in r)),'write',round(sum(8e-6*v[2] for v in r)),'out',round(sum(20e-6*v[3] for v in r)))
comp=sum(1 for a,b in zip(r,r[1:]) if (a[1]+a[2])-(b[1]+b[2])>60000 and b[1]+b[2]>50000); print('compactions',comp)
def sim(at,base,summ=18000):
    ctx=base;p=None;c=0;n=0;tot=0
    for a in r:
        t=a[1]+a[2]; g=max(0,t-p) if p is not None and t>=p-5000 else 0
        p=t
        miss=a[1]<.5*t and t-a[1]>40000   # cache gone cold
        if ctx+g>at:
            c+=.4e-6*ctx+20e-6*summ+8e-6*(base-25000); ctx=base; n+=1; miss=False
        c+=(8e-6 if miss else .4e-6)*ctx+8e-6*g+20e-6*a[3]; ctx+=g; tot+=ctx
    return round(c),n,round(tot/len(r))
for base in (110000,92000,70000,50000):
    for w in (400,300,250,200,150,100):
        at=w*1000*.914
        if at<base+15000: print(base,w,'no room'); continue
        print('base',base,'window',w,'k: $%d, %d compactions, mean ctx %d'%sim(at,base))
