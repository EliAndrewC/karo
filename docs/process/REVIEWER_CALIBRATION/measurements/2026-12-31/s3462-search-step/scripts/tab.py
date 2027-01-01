# tables every replay of both arms: turns, minutes, dollars, tokens and verdict words
import json,glob,re,collections
B='/ext/builds/scratch/'; T=collections.defaultdict(lambda:[0,0,0,0])
for arm,g in (('old-without',B+'standalone-s3426-trial/*/run-*.json'),('old-with',B+'standalone-s3462-with/*/run-*.json'),('new-with',B+'standalone-s3462-with-new/*/run-*.json'),('new-without',B+'standalone-s3462-without/*/run-*.json')):
    for f in sorted(glob.glob(g)):
        try: r=json.load(open(f))
        except Exception: print('BAD',f); continue
        t=r['result']; v=re.findall(r'BLOCKED|CLEAR',t)
        k=glob.glob('/home/agent/.claude/projects/*/'+r['session_id']+'.jsonl')
        print(arm,f.split('/')[-2],f[-6],r['num_turns'],round(r['duration_ms']/6e4,1),round(r['total_cost_usd'],2),v[:3],r.get('is_error'),'|',t.strip()[:70].replace('\n',' '))
        x=T[arm]; x[0]+=1; x[1]+=r['total_cost_usd']; x[2]+=r['duration_ms']/6e4; x[3]+=r['num_turns']
for a,x in T.items(): print(a,x[0],'runs $',round(x[1],2),'min',round(x[2],1),'turns',x[3])
