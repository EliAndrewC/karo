# What stood in the saved results of LISTS=1 calls (S3152): python3 -I saved.py <since> <until>
import glob,json,re,sys
S,U=sys.argv[1:3]
rows=[]
for f in glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl')+glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl'):
    start='';cmds={}
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except ValueError:continue
        start=start or d.get('timestamp','')
        if start and not S<=start<U:break
        c=(d.get('message') or {}).get('content')
        if not isinstance(c,list):continue
        for b in c:
            if b.get('type')=='tool_use':cmds[b['id']]=str((b.get('input')or{}).get('command',''))
            elif b.get('type')=='tool_result':
                cmd=cmds.get(b['tool_use_id'],'')
                if not re.search(r'plan-section[^;&|]*LISTS=\d',cmd):continue
                x=b.get('content');x=x if isinstance(x,str) else ''.join(y.get('text','') for y in x or [])
                m=re.search(r'saved to:? (\S+)',x);saved=bool(m)
                if m:
                    try:x=open(m[1],errors='replace').read()
                    except OSError:x=''
                i=x.find('==> ');at=x.find('question lists alone')
                a=x.rfind('==> ',0,at) if at>=0 else x.find('==> part ')
                e=x.find('Each answer names what was seen',a);e=x.find('\n',e)
                own=(e if e>0 else len(x))-a if a>=0 else 0
                rows.append((saved,len(x),own,(re.search(r'plan-section[^;&|]*?T=(\S+)',cmd) or [0,''])[1],bool(re.sub(r'(cd \S+|export [^;&]*|make plan-section[^;&|]*)','',cmd).strip(' ;&\n'))))
rows=sorted({r for r in rows if r[2]})  # a resumed session's transcript holds the same call again
own=sorted(r[2] for r in rows)
print('saved: own print 30000 or less, other commands beside it:',sum(r[0] and r[2]<=30000 and r[4] for r in rows),' over 28000:',sum(o>28000 for o in own))
print('asked in a call of its own:',sum(not r[4] for r in rows))
print(len(rows),'prints; saved',sum(r[0] for r in rows))
print('own print over 30000:',sum(o>30000 for o in own),'over 24000:',sum(o>24000 for o in own),'largest',own[-5:])
for r in rows:
    if r[0] or r[2]>28000:print(*r)
