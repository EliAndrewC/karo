# each crate's cost by time window under its one name, old and new, and how many crates stand past each bar
import sys,json,glob,os,collections,datetime
def read(since,until):
    P=lambda s:datetime.datetime.fromisoformat(s+'+00:00').timestamp()
    S=collections.defaultdict(lambda:[0,0.0,0.0]); tot=0;seen=set()
    nm=lambda c:c.replace('-','_').replace('l7r_','karo_')
    for p in glob.glob(sys.argv[1]+'/karo-events/*.jsonl'):
        if os.path.getmtime(p)<P(since): continue
        for l in open(p,errors='replace'):
            if '"units"' not in l: continue
            e=json.loads(l)
            if not(since<=e.get('t0','')<until) or e.get('step') not in('build',): continue
            k=(e.get('t0'),e.get('clone'),e.get('run'))
            if k in seen: continue
            seen.add(k)
            why={nm(u['crate']):u.get('why') or '' for u in e['units'] if u.get('kind','').startswith('lib')}
            for u in e['units']:
                s=u.get('secs') or 0
                if u.get('served') or not s: continue
                tot+=s;c=nm(u['crate']);w=u.get('why') or '';r=c;v={c}
                while w.startswith('dep '):
                    r=nm(w[4:])
                    if r in v or r not in why: break
                    v.add(r);w=why[r]
                if w.startswith('file '): S[r][2 if r!=c else 1]+=s; 
                if w.startswith('file ') and r==c: S[c][0]+=1
    return S,tot
W=[("2026-12-25T22:00","2026-12-28T04:00"),("2026-12-25T22:00","2027-01-01T22:00"),("2026-12-28T04:00","2026-12-30T00:00"),("2026-12-30T00:00","2027-01-02T10:00")]
R=[read(*w) for w in W]
for (S,t),w in zip(R,W): print(w,round(t/60),'min', {b:sum(1 for x in S.values() if 100*(x[1]+x[2])/t>=b) for b in(.45,.5,1,1.5,2,3)})
names=sorted(R[1][0],key=lambda c:-sum(R[1][0][c][1:]))[:24]+['karo_gate_lane','karo_guard_command_rules','karo_guard_run_state','karo_gate_rustc']
for c in names: print(f"{c:28}",*[f"{100*S[c][1]/t:5.2f}+{100*S[c][2]/t:5.2f} ({(S[c][1]+S[c][2])/60:5.0f}m)" for S,t in R])
