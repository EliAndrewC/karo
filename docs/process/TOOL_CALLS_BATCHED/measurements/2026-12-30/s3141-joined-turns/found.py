# S3141: turns that only read ranges, every range holding a line that a search of the turn before printed: what one search that prints
# whole functions could have given. Read-only. usage: found.py <ISO since>
import json,re,sys,glob,os,collections
since=sys.argv[1]
def text(c):
    if isinstance(c,str): return c
    return '\n'.join(x.get('text','') for x in c or [] if isinstance(x,dict))
W=G=0;N=pure=allhit=some=0;who=set();szs=[];ex=[]
for f in glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-b[0-9]*/*.jsonl')):
    turns=[];ids={};first=None;res={}
    for l in open(f):
        try:x=json.loads(l)
        except: continue
        if first is None and x.get('type')=='user': first=(x['timestamp'],text(x['message']['content']))
        if x.get('type')=='user' and isinstance(x['message']['content'],list):
            for c in x['message']['content']:
                if c.get('type')=='tool_result': res[c['tool_use_id']]=text(c.get('content'))
        if x.get('type')=='assistant':
            i=x['message']['id']
            if i not in ids: ids[i]=len(turns);turns.append([])
            for c in x['message']['content']:
                if c['type']=='tool_use': turns[ids[i]].append((c['input'].get('command') or c['name']+json.dumps(c['input']),c['id']))
    if not first or first[0]<since or 'BUILDER-BRIEF' not in first[1]: continue
    turns=[t for t in turns if t]
    if not any('make builder-done' in s for t in turns for s,_ in t): continue
    N+=1; hits=None
    for t in turns:
        for c,_ in t: W+=bool(re.search(r'git grep[^|;]* -\w*W|function-context',c)); G+=bool(re.search(r'\bgrep\b',c))
    for t in turns:
        s='\n'.join(x for x,_ in t)
        rs=[(int(a),int(b),n) for q,files in re.findall(r"sed -n ['\"]?([\d,;p$ ]+)['\"]? *([^;|&<>\n]+)",s) for a,b in re.findall(r'(\d+),(\d+)p',q) for n in re.findall(r'(\w+)\.rs',files)]
        other=bool(re.search(r"<<|sed -i|perl -\S*i|make |grep|cat |python|Agent|Edit|Write|find ",s))
        if rs and not re.search(r"<<|sed -i|perl -\S*i|make |python|Agent|Edit|Write",s):
            pure+=1
            if hits is not None:
                got=[any(a<=k<=b for k in hits.get(n,())) for a,b,n in rs]
                if all(got): allhit+=1; who.add(f); szs.append(sum(b-a for a,b,_ in rs)); ex.append(s[:300])
                elif any(got): some+=1
        hits=collections.defaultdict(set)
        for c,i in t:
            fs=re.findall(r'(\w+)\.rs',c)
            for l in res.get(i,'').split('\n'):
                m=re.match(r'(?:\S*?(\w+)\.rs[:-])?(\d+)[:-]',l)
                if m:
                    for n in ([m[1]] if m[1] else set(fs)): hits[n].add(int(m[2]))
print(N,'builders; turns that only read, ranges of Rust among them',pure,'; every range holds a line found the turn before',allhit,'by',len(who),'; some of them',some)
szs.sort(); print('lines read, middle',szs[len(szs)//2] if szs else 0)
print('calls with git grep -W',W,'of',G,'that search')
