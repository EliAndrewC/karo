# Counts the stopped pairs whose files say nothing in common that S3413's two changes settle, and what the rest stopped on:
# python3 left.py <start, ISO UTC>. Reads what replay.py beside it reads; writes nothing.
import sys
import os
__file__=os.path.join(os.path.dirname(os.path.abspath(__file__)),'replay.py');exec(open(__file__).read())
why=collections.defaultdict(dict)
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    if e.get('event')=='hand-in-conflict':
        for q in e['paths']:
            if ' (' in q: f,r=q.split(' (',1); why[e['detail'],e['utc']][f]=r
# the stops on the make table that the rule settles, by rows.py beside this
said=subprocess.run([sys.executable,os.path.join(os.path.dirname(__file__),'rows.py'),since],capture_output=True,text=True).stdout
rowed={(l.split(' conflicts ')[0][21:],l[:20]) for l in said.split('\n') if '- settled ;' in l}
n=collections.Counter();kinds=collections.Counter()
for x,y in pairs:
    X,Y=T[x],T[y]
    if meet(say(X),say(Y)): continue
    hit=[(d,u,f) for d,o in((x,Y),(y,X)) for u,ps in conf[d] for f in ps if f in o[5]]
    if not hit: continue
    now={p for p,w in first[y].items() if w<=X[0]}
    fs={f for d,u,f in hit}
    M,S='scripts/make/CLAUDE.md','rust/gate/crates/checks/builder-steps.json'
    h=bool((X[7]|pages(X))&now); rest={f for d,u,f in hit if not(f==M and (d,u) in rowed)}
    m=not rest; b=rest<={S}
    n['all']+=1;n['handout']+=h;n['make row']+=m and not h;n['builder-steps.json, merged by key since']+=b and not m and not h
    if not(h or b):
        n['left']+=1
        for d,u,f in hit: kinds[('tests' if 'test' in f else f.rsplit('.',1)[-1]),re.sub(r'`.*','',why[d,u].get(f,'?'))[:60]]+=1
print(n)
for k in kinds.most_common(14): print(k)
