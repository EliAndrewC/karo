# S3141: what each make decide, builder-checks and builder-done answered, for the turns asked again. Read-only. usage: reruns.py <ISO since> <file for the answers>
import json,re,sys,glob,os,collections
since=sys.argv[1]
def text(c):
    if isinstance(c,str): return c
    return '\n'.join(x.get('text','') for x in c or [] if isinstance(x,dict))
out=open(sys.argv[2],'w');C=collections.Counter()
for f in glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-b[0-9]*/*.jsonl')):
    first=None;calls={};done=False;rows=[]
    for l in open(f):
        try:x=json.loads(l)
        except: continue
        if first is None and x.get('type')=='user': first=(x['timestamp'],text(x['message']['content']))
        if x.get('type')=='assistant':
            for c in x['message']['content']:
                if c['type']=='tool_use' and c['name']=='Bash': calls[c['id']]=c['input'].get('command','')
        if x.get('type')=='user' and isinstance(x['message']['content'],list):
            for c in x['message']['content']:
                if c.get('type')=='tool_result':
                    s=calls.get(c['tool_use_id'],''); r=text(c.get('content'))
                    for t in('decide','builder-checks','builder-done'):
                        if re.search(r'make %s\b'%t,s): rows.append((t,r)); done|=t=='builder-done'
    if not first or first[0]<since or 'BUILDER-BRIEF' not in first[1] or not done: continue
    name=re.search(r'BUILDER-BRIEF \S+ (\S+)',first[1]); name=name and name[1]
    for t,r in rows:
        C[t]+=1; C[t+' refused']+=bool(re.search(r'Error \d|refused -|REFUSED',r)); out.write('##### %s %s\n%s\n'%(t,name,r))
print(C)
