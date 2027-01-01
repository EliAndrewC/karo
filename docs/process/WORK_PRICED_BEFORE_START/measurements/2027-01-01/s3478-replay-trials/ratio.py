# finds how many times its recorded run's list price a finished replay cost, over every trial still on disk
import json,glob,os,collections,re
def P(m): return {'opus':(4,5,8,.2,20),'haiku':(.1,.125,.2,.01,.5)}.get(next((k for k in('opus','haiku') if k in m),''),(2,2.5,4,.1,10))
R=collections.defaultdict(list);seen=set()
for f in sum((glob.glob('/ext/builds/scratch/standalone-*/'+d+'run-*.json') for d in ('','*/')),[]):
    try:d=json.load(open(f));m=json.load(open(os.path.dirname(f)+'/meta.json'));c=d['total_cost_usd']
    except Exception: continue
    u={}
    try:
        for l in open(m['recorded']):
            r=json.loads(l)
            if r.get('type')=='assistant' and r['message'].get('usage'):
                x=r['message'];o=u.setdefault(x['id'],[0]*5);y=x['usage'];cc=y.get('cache_creation') or {}
                h=cc.get('ephemeral_1h_input_tokens',0)
                for i,v in enumerate((y['input_tokens'],y.get('cache_creation_input_tokens',0)-h,h,y.get('cache_read_input_tokens',0),y['output_tokens'])):o[i]=max(o[i],v)
    except Exception as e: continue
    if not u: continue
    mod=next(iter(d['modelUsage']),'')
    q=sum(v*p for o in u.values() for v,p in zip(o,P(mod)))/1e6
    R[(m['agent'],re.search(r's\d+[^/]*',f).group(0)[:14],mod,m.get('as_subagent'))].append((c,q))
for k,v in sorted(R.items(),key=str):
    a=sum(x[0] for x in v);b=sum(x[1] for x in v);print(k,len(v),'mean $%.2f recorded $%.2f ratio %.1f'%(a/len(v),b/len(v),a/b))
a=sum(x[0] for v in R.values() for x in v);b=sum(x[1] for v in R.values() for x in v);print(sum(map(len,R.values())),a/b)
