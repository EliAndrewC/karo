# Builders begun since DAY, by whether their task's file named a rule as they started: how many were shown a rule's entries by `make
# plan-section`, how many ran `make rule-history`, how many of those for a rule already shown, and how many then opened its card, history or
# ident.json. A call written inside a heredoc is no call. Run: python3 -I after.py <DAY, as 2026-12-28T16:07>
import collections, glob, json, os, re, sys

DAY = sys.argv[1]
rows = []
for f in glob.glob(os.path.expanduser('~/.claude/projects/*worktrees-b*/**/*.jsonl'), recursive=True):
    start = None
    brief = False
    for l in open(f, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        start = start or d.get('timestamp')
        if start and start < DAY: break
        if d.get('type') == 'user':
            brief = 'BUILDER-BRIEF ' in l and 'KIND=' in l
            break
    if brief and start and start >= DAY: rows.append({'f': f})
RUN=re.compile(r'(?:^|[;&|(\n]|\bdo\b|\d )\s*(?:timeout \d+ )?make rule-history')
T=collections.defaultdict(collections.Counter);sz=collections.defaultdict(list);edits=[0,0]
for r in rows:
    field=None;n=0;rh=None;want=None;names={};shown=set();c0=collections.Counter();ps_after=False;same=False;by=0
    for l in open(r['f'],errors='replace'):
        try:d=json.loads(l)
        except:continue
        c=(d.get('message') or {}).get('content') if isinstance(d.get('message'),dict) else None
        for x in c if isinstance(c,list) else []:
            if x.get('type')=='tool_result':
                t=x.get('content');t=t if isinstance(t,str) else ' '.join(y.get('text','') for y in t or [])
                if field is None:
                    m=re.search(r'^rule: (.*)$',t,re.M)
                    if m: field=m.group(1)
                if 'WHAT WAS TRIED BEFORE' in t and names.get(x['tool_use_id'])=='ps': shown|=set(re.findall(r'([A-Z][A-Z_]{5,}\.[a-z_0-9]+): \d+ to read first',t))
                if names.get(x['tool_use_id'])=='open': by+=len(t)
            if x.get('type')=='tool_use':
                n+=1
                cmd=x['input'].get('command','') if x['name']=='Bash' else x['input'].get('file_path','') if x['name']=='Read' else ''
                bare=re.sub(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b",'',cmd,flags=re.S)
                if 'plan-section' in bare:
                    names[x['id']]='ps'
                    if rh: ps_after=True
                if x['name']=='Bash' and RUN.search(bare):
                    m=re.findall(r'make rule-history[^\n;|&]*?RULE="?([A-Z_]+)\.([a-z_0-9]+)',bare)
                    for I,q in m:
                        if I+'.'+q in shown: same=True
                    if m and not rh: rh=n;want=m[0][0]
                if want and rh and re.search(r'docs/process/\S*'+want+r'|\$[A-Z]/(history|ident|CLAUDE)',bare) and not re.search(r'sed -i|git (add|commit)',bare):
                    names.setdefault(x['id'],'open')
                    for k,p in (('card','CLAUDE'),('history','history'),('ident','ident.json')):
                        if p in bare: c0[k]=1
    g='rule named' if field and re.match(r'(serves|changes|adds)',field) else 'no rule yet'
    t=T[g];t['builders']+=1;t['shown']+=bool(shown);t['ran']+=bool(rh);t['ran for a rule shown']+=same
    if rh:
        t['opened after']+=bool(c0);t['ps after']+=ps_after
        for k in c0:t['open '+k]+=1
        sz[g].append(by)
for g in T: print(g,dict(T[g]),'median bytes of calls opening the pages',sorted(sz[g])[len(sz[g])//2],'sum',sum(sz[g]))
