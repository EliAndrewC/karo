# sets each step that the walk asked of in the last seven days beside the flags of make step-times on that day
import subprocess
GIT=subprocess.check_output(['git','rev-parse','--path-format=absolute','--git-common-dir'],text=True).strip()
import json,collections
rows=[json.loads(l) for l in open(GIT+'/karo-lane/pace.jsonl') if l.strip()]
looks=[r for r in rows if 'utc' in r]
ans={r['answered']:r.get('answers') or {} for r in rows if 'answered' in r}
st=json.load(open('rust/gate/crates/checks/builder-steps.json'))['steps']
log={s['step']:s.get('logged') or [] for s in st}
moves=collections.defaultdict(list)
for l in subprocess.check_output(['make','-s','step-times','TEXT=1','DAYS=14'],text=True).splitlines():
    w=l.split()
    if len(w)==4 and w[1] in('raised','ended'): moves[w[3]].append((w[0],w[2],w[1]))
known={json.loads(l).get('step') for l in open(GIT+'/karo-lane/step-times.jsonl')}
def stood(step,day):
    on=set()
    for d,k,m in sorted(moves.get(step,[])):
        if d<=day: (on.add if m=='raised' else on.discard)(k)
    return on
yes=no=0;tk=collections.Counter();miss=collections.defaultdict(list)
for r in looks:
    for x in ((r.get('walk') or {}).get('steps') or []):
        if not x['asks']: continue
        n=x['step'];names=log.get(n) or [n.replace('make ','make:')if n.startswith('make ') else n]
        
        g=set(names)
        for a in [n]+names:
            for p in ('builder-checks','builder-done'):
                a=a.replace(p+': check ',p+':check:').replace(p+': part ',p+':').replace(p+': ',p+':')
            g.add(a.replace('make ','make:') if a.startswith('make ') else a)
        if 'rust test --reaching' in n: g.add('builder-checks:test')
        for a in list(g):
            for p in ('write','apply','keep','tick'):
                g.add(a.replace('builder-done:','builder-done:%s:'%p))
        names=sorted(g)
        day=r['utc'][:10];f={a:stood(a,day) for a in names};hit=any(f.values())
        a=ans.get(r['utc'],{}).get(n,'none')
        v=a.split()[0]
        tk[(v,hit)]+=1
        if not hit: miss[n].append((r['utc'][:16],v,x['clock'],x.get('should'),[a for a in names if a in known][:3],a[:90]))
print(tk)
for k,v in miss.items(): print(k,*v[:3],sep='\n    ')
