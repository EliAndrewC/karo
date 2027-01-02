# shares of today's crates alone, over seven days, as the command counts them after its mend
import sys,json,glob,os,collections,subprocess,re
ours={m.replace('-','_') for m in re.findall(r'^[^:]*:name = "([^"]+)"',subprocess.run(['git','grep','-E','^name = ','--','rust/**/Cargo.toml'],capture_output=True,text=True).stdout,re.M)}
S=collections.Counter();tot=un=0
for p in glob.glob(sys.argv[1]+'/karo-events/*.jsonl'):
    for l in open(p,errors='replace'):
        if '"units"' not in l or '"build"' not in l: continue
        e=json.loads(l)
        if e.get('step')!='build' or not e.get('t0','')>='2026-12-26T10:22': continue
        why={u['crate']:u.get('why') for u in e['units'] if u.get('kind','').startswith('lib')}
        for u in e['units']:
            s=u.get('secs') or 0
            if u.get('served') or u['crate'] not in ours: continue
            tot+=s;r=u['crate'];w=u.get('why') or '';v={r}
            while w.startswith('dep '):
                r=w[4:]; w=(why.get(r) or '') if r not in v else ''; v.add(r)
            if w.startswith('file ') and r in ours: S[r]+=s
            else: un+=s
print(len(ours),round(tot/60),round(un/60)); print([(k,round(100*x/tot,2)) for k,x in S.most_common(20)])
