# Which kinds of run passed 30 minutes and three times their usual time, a day: python3 -I long-runs.py <git common dir> <from day> <to day>
# Reads karo-lane/step-times.jsonl, a line a step a day with its median and longest in seconds; the promotion's runs also from lane.jsonl.
import json, sys
common, lo, hi = sys.argv[1:4]
rows = {}
for line in open(common + '/karo-lane/step-times.jsonl'):
    r = json.loads(line)
    if lo <= r['day'] <= hi: rows[r['day'], r['step']] = r
far = [r for r in rows.values() if (r['longest'] or 0) >= 1800 and r['longest'] > 3 * (r['median'] or 0)]
print('steps', len({r['step'] for r in rows.values()}), 'step-days', len(rows), 'runs', sum(r['runs'] for r in rows.values()), 'FAR step-days', len(far))
for r in sorted(far, key=lambda r: (r['step'], r['day'])): print(r['step'], r['day'], 'median', r['median'], 'longest', r['longest'], 'runs', r['runs'])
runs = {}
for line in open(common + '/karo-lane/lane.jsonl'):
    if '"event":"run"' not in line: continue
    r = json.loads(line)
    if r.get('tier') == 'check' and lo <= r['utc'][:10] <= hi: runs[r['utc'], r['id']] = r['minutes']
m = sorted(runs.values())
print('promotion runs', len(m), 'median', m[len(m) // 2], 'over 15 minutes', sum(x > 15 for x in m), 'over 30', sum(x > 30 for x in m), 'over 60', sum(x > 60 for x in m), 'longest', m[-1])
