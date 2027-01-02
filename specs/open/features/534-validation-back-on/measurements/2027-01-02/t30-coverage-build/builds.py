# Lists every coverage and lint build since a time: seconds, crates, units by kind, served and processor seconds.
import json,pathlib,sys,collections
import datetime
w=lambda t:datetime.datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()
since,steps=sys.argv[1],sys.argv[2].split(',')
for p in sorted(pathlib.Path('/karo/.git/karo-events').glob('*.jsonl')):
    for l in p.open(errors='replace'):
        if not any(f'"step":"{s}"' in l for s in steps): continue
        try: r=json.loads(l)
        except ValueError: continue
        if r.get('t0','')<since: continue
        u=r.get('units') or []
        c=collections.Counter((x.get('kind','?')[:9],bool(x.get('served'))) for x in u)
        print(r['t0'],r['step'],r.get('clone','').split('/')[-1][:12],'s',round((w(r['t1'])-w(r['t0']))),'code',r.get('code'),r.get('make'),'n',len(r.get('crates') or r.get('manifests') or []),'units',len(u),dict(c),'unit-secs',round(sum(x.get('secs') or 0 for x in u)),'cpu',r.get('cpu'))
