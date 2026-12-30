import re,glob,os,time,collections
cut=time.mktime(time.strptime('2026-12-29','%Y-%m-%d'))
seen=set();runs=0;kinds=collections.Counter();un=0;mix=0
pat=re.compile(r'  (rust/\S+?\.rs):(\d+): (assert\w*)! message (.*?)(?=\\n)')
for f in glob.glob('/home/agent/.claude/projects/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<cut: continue
    for l in open(f,errors='replace'):
        if 'so cover would name it (451 T114' not in l or '"tool_result"' not in l: continue
        m=re.search(r'"timestamp":"([^"]+)"',l); t=m.group(1) if m else ''
        if t<'2026-12-29T19:42': continue
        h=pat.findall(l)
        if not h or 'builder-checks' not in l and 'rust-checks' not in l: continue
        k=(os.path.basename(f),tuple(h))
        if k in seen: continue
        seen.add(k);runs+=1
        eq=[x for x in h if x[2]!='assert' and '{' in x[3]]
        kinds['all eq-value' if len(eq)==len(h) else 'some' if eq else 'none']+=1
print(runs,kinds)
