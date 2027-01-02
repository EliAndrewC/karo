# lists the gate program builds of the 24 hours to the second complaint whose task changed gate crates, with make's target and every gate crate changed
import json,glob,subprocess,re,collections
from datetime import datetime as d
t=lambda s:d.fromisoformat(s.replace('Z','+00:00'))
log=subprocess.run(['git','-C','/karo','log','staging','--no-merges','--since=2026-12-27T20:00:00Z','--until=2026-12-30T12:00:00Z','--format=%x01%h %s','--name-only'],capture_output=True,text=True).stdout
files=collections.defaultdict(set)
for c in log.split('\x01')[1:]:
    h,_,fs=c.partition('\n')
    if ':' not in h: continue
    for w in re.findall(r'\w+',h.split(':')[0]):
        for f in fs.split():
            if f.startswith('rust/gate/') and 'tests' not in f and not f.endswith('.md'): files[w].add('/'.join(f.split('/')[3:4]))
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"tool-build"' not in l: continue
        r=json.loads(l)
        if not ('2026-12-28T17:06'<=r['t0']<'2026-12-29T17:06') or '/.worktrees/b' not in r['clone'] or not r.get('rebuilt'): continue
        m=re.match(r'l7r-gate-(\w+)$',r['name'])
        if not m: continue
        a=m[1]; fs=files.get(r.get('task'),set())
        if any(x==a or x.startswith(a+'_') for x in fs): continue
        print(r['t0'][8:16],r.get('task'),a,'make',r.get('make') or '-',round((t(r['t1'])-t(r['t0'])).total_seconds()),'s',sorted(fs)[:14], (r.get('kept_why') or '')[:40],'|',str(r.get('wide'))[:60])
