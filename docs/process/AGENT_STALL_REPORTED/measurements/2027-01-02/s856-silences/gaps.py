# finds how long an agent at work ever goes without writing its transcript, over the last 1,500 agents
import glob,json,os
from datetime import datetime
fs=sorted(glob.glob(os.path.expanduser('~/.claude/projects/-karo*/*/subagents/agent-*.jsonl')),key=os.path.getmtime)[-1500:]
g=[];n=0
for f in fs:
    p=None;ended=False;tool=''
    for l in open(f,errors='replace'):
        try:r=json.loads(l)
        except:continue
        t=r.get('timestamp');k=r.get('type')
        if not t or k not in('user','assistant','api-request'):continue
        t=datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()
        if p and not ended:
            n+=1;g.append((t-p,pk,k,tool,f[-95:]))
        ct=(r.get('message')or{}).get('content');ty=[b.get('type') for b in ct] if isinstance(ct,list) else []
        if 'tool_use' in ty:tool=[b['name'] for b in ct if b['type']=='tool_use'][0]
        ended=(k=='assistant' and 'text' in ty and 'tool_use' not in ty) or 'Request interrupted' in l[:0]+str(ct)[:80]
        p=t;pk=k
g.sort(reverse=True)
print(len(fs),n);[print(round(x[0]),*x[1:]) for x in g[:12]]
for b in(600,900,1200):print(b,sum(x[0]>b for x in g))
