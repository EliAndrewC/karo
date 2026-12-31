# The main session's first request after its last summary, as sent: characters by part, from its transcript's api-request rows
import json,sys,collections
rows=[];blob={};tools=None
for l in open(sys.argv[1],errors='replace'):
    if 'api-request' not in l and 'compact_boundary' not in l and '"usage"' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    t=d.get('type')
    if t=='api-request-blob':blob[d['hash']]=d['message']
    if t=='api-request-shape':shape=d
    if d.get('subtype')=='compact_boundary':rows=[];b=d
    rows.append((d,globals().get('shape')))
req=[(d,s) for d,s in rows if d.get('type')=='api-request']
print({k:(str(v)[:200]) for k,v in req[0][0].items()})
d=req[0][0];ms=next((v for k,v in d.items() if isinstance(v,list)),None)
json.dump({'req':d,'shape':req[0][1]},open('/tmp/request.json','w'))
C=collections.Counter()
s=req[0][1]['shape'];C['system prompt']=len(json.dumps(s['system']))
for t in s['tools']:C['tool '+t['name']]=len(json.dumps(t))
def walk(x):
    if isinstance(x,str) and x in blob:return [blob[x]]
    if isinstance(x,list):return [m for y in x for m in walk(y)]
    if isinstance(x,dict):return [m for y in x.values() for m in walk(y)]
    return []
msgs=walk(d);print('messages',len(msgs))
for m in msgs:
    c=m['content']
    for b in ([{'type':'text','text':c}] if isinstance(c,str) else c):
        n=len(json.dumps(b));x=b.get('text','') if isinstance(b.get('text'),str) else ''
        k=m['role']+' '+b['type']
        for w,name in(('Codebase and user instructions','instructions'),('skills are available','skills'),('gent types','agent types'),('MCP Server Instructions','connectors'),('deferred tools','deferred names'),('continued from a previous','summary')):
            if w in x[:3000]:k=name;break
        C[k]+=n
        if n>6000:print(n,k,x[:80].replace('\n',' '))
tot=sum(C.values());u=next(d['message']['usage'] for d,_ in rows if d.get('type')=='assistant' and 'usage' in d.get('message',{}))
tk=sum(u.get(k,0) for k in('input_tokens','cache_read_input_tokens','cache_creation_input_tokens'));print('total chars',tot,'tokens',tk)
for k,v in C.most_common(45):print(k,v,round(v*tk/tot))
print('claude-artifacts tools',sum(v for k,v in C.items() if 'claude-artifacts' in k),'all tools',sum(v for k,v in C.items() if k.startswith('tool ')))
