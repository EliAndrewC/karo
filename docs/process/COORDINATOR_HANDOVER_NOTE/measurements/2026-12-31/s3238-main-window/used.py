# counts, from the main session's transcript: tool uses by name since 14 days back, skills, agent types, and attachments by kind
import json,sys,collections,datetime
since=sys.argv[2]; C=collections.Counter();S=collections.Counter();A=collections.Counter();last={};first=None;T=collections.Counter();comp=[];cmd=collections.Counter();att={}
import re
for l in open(sys.argv[1],errors='replace'):
    try:d=json.loads(l)
    except Exception:continue
    t=d.get('timestamp') or ''
    if t and t<since: continue
    if t and not first:first=t
    if d.get('isSidechain'):continue
    T[d.get('type')]+=1
    if d.get('subtype')=='compact_boundary':comp.append((t,d.get('compactMetadata')))
    m=d.get('message') or {}
    c=m.get('content') if isinstance(m,dict) else None
    if d.get('type')=='assistant' and isinstance(c,list):
        for b in c:
            if b.get('type')=='tool_use':
                k=(b['id']);
                if k in last: continue
                last[k]=1
                n=b['name'];C[n]+=1;i=b.get('input') or {}
                if n=='Skill':S[i.get('skill')]+=1
                if n=='Agent':A[i.get('subagent_type')]+=1
    if d.get('type')=='user':
        s=json.dumps(c) if c else ''
        for x in re.findall(r'<command-name>([^<]+)',s):cmd[x]+=1
    if d.get('type')=='attachment':
        a=d['attachment'];k=a.get('type');s=len(json.dumps(a));o=att.setdefault(k,[0,0,None,None]);o[0]+=1;o[1]=s;o[2]=t;o[3]=list(a)
print('from',first);print('types',T);print('tools',C.most_common());print('skills',S.most_common());print('commands',cmd.most_common(40));print('agents',A.most_common());print('compactions',len(comp),comp[-2:])
for k,v in sorted(att.items(),key=lambda x:-x[1][1]):print(k,v)
