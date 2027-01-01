# lists what the three parts to be taken out named in the kept looks of the last seven days
import subprocess
GIT=subprocess.check_output(['git','rev-parse','--path-format=absolute','--git-common-dir'],text=True).strip()
import json,collections,sys
rows=[json.loads(l) for l in open(GIT+'/karo-lane/pace.jsonl') if l.strip()]
looks=[r for r in rows if 'utc' in r and r['utc']>='2026-12-25']
print(len(looks),looks[0]['utc'],looks[-1]['utc'])
t=collections.Counter();s=collections.Counter();e=[];w=collections.Counter();ans=collections.defaultdict(list)
for r in looks:
    if 'crates-tests-slower' in r['past']: t[json.dumps(r['tests'])[:600]]+=1
    if 'hook-suites-slower' in r['past']: s[json.dumps(r['suites'])[:600]]+=1
    if 'crate-times-usual' in r['past']:
        e.append((r['utc'],r['past']['crate-times-usual'],len(r['tasks'])))
    for x in ((r.get('walk') or {}).get('steps') or []):
        if x['asks']: w[x['step']]+=1
print('TESTS');[print(k,v) for k,v in t.items()]
print('SUITES');[print(k,v) for k,v in s.items()]
print('EACH',e)
print('WALK',w.most_common())
for r in rows:
    for k,v in (r.get('answers') or {}).items():
        if k in('crates-tests-slower','hook-suites-slower','crate-times-usual') or ':' in k or k.startswith('make ') or 'time' in k: ans[k].append((r['answered'],v[:140]))
for k,v in ans.items():
    print('ANS',k,len(v)); [print('   ',*x) for x in v[-4:]]
