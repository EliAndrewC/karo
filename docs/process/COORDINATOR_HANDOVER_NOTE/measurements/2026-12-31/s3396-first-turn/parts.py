# The first request after each summary of the main session: characters by part, from its transcript's api-request rows (S3396)
import json,sys,collections
blob={};shape=None;pend=False;b=None;first=None;out=[]
since=sys.argv[2]
def walk(x):
    if isinstance(x,str) and x in blob:return [blob[x]]
    if isinstance(x,list):return [m for y in x for m in walk(y)]
    if isinstance(x,dict):return [m for y in x.values() for m in walk(y)]
    return []
for l in open(sys.argv[1],errors='replace'):
    if 'api-request' not in l and 'compact_boundary' not in l and '"usage"' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    t=d.get('type')
    if t=='api-request-blob':blob[d['hash']]=d['message']
    if t=='api-request-shape':shape=d
    if d.get('subtype')=='compact_boundary':b=d;first=None;done=False
    if b and t=='api-request' and first is None and d.get('timestamp',b['timestamp'])>=b['timestamp']:first=(d,shape)
    if b and first and not done and t=='assistant' and 'usage' in d.get('message',{}) and not d.get('isSidechain'):
        u=d['message']['usage'];tk=sum(u.get(k,0) for k in('input_tokens','cache_read_input_tokens','cache_creation_input_tokens'))
        done=True;out.append((b['timestamp'],tk,first,walk(first[0]),b.get('compactMetadata',{}).get('trigger')))
for ts,tk,(rq,sh),ms,tr in out:
    if ts<since:continue
    print('==',ts,tk,tr,'messages',len(ms))
    C=collections.Counter();s=sh['shape'];C['system']=len(json.dumps(s['system']))
    C['tools']=sum(len(json.dumps(x)) for x in s['tools'])
    for m in ms:
        c=m['content']
        for x in([{'type':'text','text':c}] if isinstance(c,str) else c):
            n=len(json.dumps(x));y=x.get('text','') if isinstance(x.get('text'),str) else '';k=m['role']+' '+x['type']
            for w,name in(('Codebase and user instructions','instructions'),('skills are available','skills'),('gent types','agent types'),('deferred tools','deferred'),('continued from a previous','summary')):
                if w in y[:3000]:k=name;break
            C[k]+=n
    for k,v in C.most_common(14):print('  ',v,k)
last=out[-1];json.dump({'tools':last[2][1]['shape']['tools'],'system':last[2][1]['shape']['system'],'msgs':last[3]},open('/tmp/standalone-s3396-last.json','w'))
