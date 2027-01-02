# prints each tool build of the pool in the 16 hours to 2026-12-29T17:00Z beside the source folders its task's commit changed
import json,glob,subprocess,re,collections
from datetime import datetime as d
t=lambda s:d.fromisoformat(s.replace('Z','+00:00'))
log=subprocess.run(['git','-C','/karo','log','staging','--no-merges','--since=2026-12-28T20:00:00Z','--until=2026-12-30T12:00:00Z','--format=%x01%h %s','--name-only'],capture_output=True,text=True).stdout
files=collections.defaultdict(set)
for c in log.split('\x01')[1:]:
    h,_,fs=c.partition('\n'); head=h.split(':')[0]
    if ':' not in h: continue
    for w in re.findall(r'\w+',head):
        for f in fs.split():
            if f.startswith('rust/'):
                files[w].add('/'.join(f.split('/')[1:4])+('(t)' if 'tests' in f else ''))
n=0
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"tool-build"' not in l: continue
        r=json.loads(l)
        if not ('2026-12-29T01:00'<=r['t0']<'2026-12-29T17:00') or '/.worktrees/b' not in r['clone'] or not r.get('rebuilt'): continue
        k=r.get('task') or ''
        print(r['t0'][8:16],f.split('/')[-1][:10],k,r['name'],round((t(r['t1'])-t(r['t0'])).total_seconds()),'s|',(r.get('kept_why') or '')[:22],'|',sorted(files.get(k,()))[:5] if k in files else 'NO COMMIT')
