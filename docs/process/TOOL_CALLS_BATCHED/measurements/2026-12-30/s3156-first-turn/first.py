# S3156: does the first turn of a builder already look for the code, by whether its prompt says the task's title? Read-only.
# usage: first.py <ISO since> [ISO until] [full]   finished builders of the pool trees that had begun before `until`
# PROCESS: TOOL_CALLS_BATCHED.lookups_together
# A first turn looks for the code where a command of it searches or reads, and is more than the rules, the plan section, the task's own file and git's state.
import json,re,sys,glob,os,statistics
since=sys.argv[1]; until=sys.argv[2] if len(sys.argv)>2 else '9'; full=len(sys.argv)>3
def text(c):
    if isinstance(c,str): return c
    return '\n'.join(x.get('text','') for x in c or [] if isinstance(x,dict))
OPENING=re.compile(r'find specs|docs/instructions/|(common|fix|light)\.md|/karo/\.git/|\$\w+|make plan-section|specs/(open|closed)/|/tmp/|git (log|status|branch|fetch|diff|show|rev-parse|merge-base)|^\s*(cd|export|echo|pwd|ls|date|true|set)\b')
LOOK=re.compile(r'\b(grep|rg|sed -n|cat|head|tail|find|awk|wc)\b')
def looks(name,i):
    if name in('Read','Grep','Glob'): return not OPENING.search(json.dumps(i))
    if name!='Bash': return False
    return any(LOOK.search(p) and not OPENING.search(p.strip()) for p in (q.split('|')[0] for q in re.split(r'&&|;|\n|\|\|',re.sub(r"'[^'\n]*'|\"[^\"\n]*\"",'Q',i.get('command','')))))
def edits(name,i):
    c=i.get('command','')
    return name in('Edit','Write') or bool(re.search(r"<<|sed -i|perl -\S*i",c))
HAND=re.compile(r'(^|[\n;&]) *(\w+=\S+ )*(timeout \d+ )?make builder-done\b')
rows=[]
for f in glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-*[0-9]/*.jsonl')):
    turns=[];ids={};first=None
    for l in open(f):
        try:x=json.loads(l)
        except: continue
        if first is None and x.get('type')=='user': first=(x['timestamp'],text(x['message']['content']))
        if x.get('type')=='assistant':
            i=x['message']['id']
            if i not in ids: ids[i]=len(turns); turns.append([])
            turns[ids[i]]+=[(c['name'],c['input']) for c in x['message']['content'] if c['type']=='tool_use']
    if not first or not since<=first[0]<until: continue
    m=re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\w+)',first[1])
    turns=[t for t in turns if t]
    if not m or not any(HAND.search(c[1].get('command','')) for t in turns for c in t): continue
    told=bool(re.search(r'(?m)^'+re.escape(m[2].split(',')[0])+r': ',first[1].split('THE TASK')[-1]))
    at=next((k for k,t in enumerate(turns) if any(edits(*c) for c in t)),len(turns))
    one=[any(looks(*c) for c in t) for t in turns[:2]]
    rows.append((told,m[2],one[0],at,len(turns),first[0]))
    if full: print('\n##',told,m[2],'looked' if one[0] else 'did not','turns before the first edit',at,'\n','\n '.join(json.dumps(c[1])[:260] for c in turns[0]))
for told in(False,True):
    r=[x for x in rows if x[0]==told]
    if r: print('prompt says the title:',told,'; builders',len(r),'; first turn looks for the code',sum(x[2] for x in r),'; turns before the first edit, middle',statistics.median(x[3] for x in r),'; from',min(x[5] for x in r),'to',max(x[5] for x in r))
