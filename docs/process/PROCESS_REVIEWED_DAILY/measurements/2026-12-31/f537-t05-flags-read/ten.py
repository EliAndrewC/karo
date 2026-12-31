# Prints for every slow-tail flag whether its slow runs pass the size its work was expected to take, then the log lines of the slowest runs
import json,re,collections,datetime
P=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
top={'under 0.1 s':.1,'some tenths':.7,'about 1 s':2,'some seconds':10,'tens of seconds':60,'minutes':600}
F=[json.loads(l[5:]) for l in open('/tmp/537-t05-text.txt') if l.startswith('FLAG ')]
cnt=collections.Counter();ls=collections.Counter();lists=collections.defaultdict(list)
for f in F:
    if f['flag']!='tail': continue
    t=top.get(f.get('should','').split(',')[0])
    m=[float(re.match(r'([\d.]+) s',x)[1]) for x in f['slowest']]
    if not m: m=[f['longest']]
    k='no estimate' if t is None else 'slowest inside its size' if max(m)<=t else 'slowest up to 3x its size' if max(m)<3*t else 'slowest 3x its size or more'
    cnt[k]+=1;ls[k]+=f['loss_s'];lists[k].append((f['step'],f['figure'],max(m),t,f['loss_s']))
for k in cnt: print(k,cnt[k],round(ls[k]),'s a day')
print('inside:',lists['slowest inside its size'][:60])
small=sum(1 for f in F if f['flag']=='tail' and f['loss_s']<10); print('tails losing under 10 s a day',small,'under 1 s',sum(1 for f in F if f['flag']=='tail' and f['loss_s']<1))
L=[json.loads(l) for l in open('/tmp/537-t05-lines.jsonl')]
for s in ('check-tier:build','builder-checks:build','rust:tool-build','check-tier:run','check-tier:suite','check-tier:shared-fill','rust-test:build','check-tier:test'):
    f=[x for x in F if x['step']==s and x['flag']=='tail'][0]
    print('==',s,'usual',f['figure'],f.get('should'))
    ends={re.search(r'to (\S+Z)',x)[1] for x in f['slowest']}
    for d in L:
        if f"{d.get('make') or d.get('src')}:{d['step']}"==s and d['t1'][:19]+'Z' in ends and P(d['t1'])-P(d['t0'])>10:
            u=d.get('units') or []
            print('  ',d['t1'][5:19],round(P(d['t1'])-P(d['t0'])),'s wall cpu',d.get('cpu'),'crates',d.get('crates') and (len(d['crates']),d['crates'][:2]),'compiled',len(u),'unit-secs',round(sum(x.get('secs') or 0 for x in u)),'longest',max([(x.get('secs') or 0,x['crate']) for x in u],default=None),{k:v for k,v in d.items() if k in('name','code','wide','asked','libraries','standing')})
