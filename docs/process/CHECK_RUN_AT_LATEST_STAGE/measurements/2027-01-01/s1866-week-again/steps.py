# The steps inside each make target of the tasks of a rows.json (hand_ins.py) under ten code lines, from the event logs, between the take and
# the hand-in: a second goes to the step under way that began last. Usage: steps.py <events folder> <rows.json> [from UTC]
import collections, glob, json, statistics, sys
from datetime import datetime
sec = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
since = sys.argv[3] if len(sys.argv) > 3 else ''
R = [r for r in json.load(open(sys.argv[2])) if r['code'] and 0 < r['n'] < 10 and r['task'].startswith('standalone S') and r['utc'] >= since]
span = {r['task'].split()[1]: (sec(r['take']), sec(r['utc']) + 60, r['m']) for r in R}
runs = collections.defaultdict(list)
for line in open(sys.argv[1] + '/standalone-tasks.jsonl', errors='replace'):
    if '"Phase"' not in line: continue
    i = line.rfind('"task":"'); t = line[i + 8:].split('"')[0] if i >= 0 else ''
    if t not in span: continue
    try: r = json.loads(line)
    except ValueError: continue
    a, b = sec(r['t0']), sec(r['t1'])
    if r.get('run') and r.get('make') and span[t][0] <= a and b <= span[t][1]: runs[t, r['make'], r['run']].append((a, b, r['step']))
by, cnt, tot = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
for (t, m, _), st in runs.items():
    cnt[m][t] += 1
    real = [s for s in st if s[2] not in ('shared-build', 'end')]
    cuts = sorted({x for s in st for x in s[:2]})
    for a, b in zip(cuts, cuts[1:]):
        on = [s for s in real if s[0] <= a and s[1] >= b]
        by[m, max(on, key=lambda s: (s[0], -s[1]))[2] if on else 'no step named'][t] += b - a
        tot[m][t] += b - a
mid = lambda c: statistics.median(c[t] for t in span)
print(len(span), 'tasks; seconds a task: median, mean, tasks that have it')
for m, c in sorted(tot.items(), key=lambda x: -sum(x[1].values()))[:8]:
    print(f"\n{m}: {mid(c):.0f} {sum(c.values()) / len(span):.0f} {len(c)}; runs a task {mid(cnt[m])} {sum(cnt[m].values()) / len(span):.1f}")
    for (_, s), d in sorted([x for x in by.items() if x[0][0] == m], key=lambda x: -sum(x[1].values()))[:14]:
        print(f"   {s}: {mid(d):.1f} {sum(d.values()) / len(span):.1f} {len(d)}")
