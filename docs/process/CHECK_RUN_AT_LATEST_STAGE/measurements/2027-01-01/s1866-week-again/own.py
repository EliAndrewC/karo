# Each compile of the test program of a small change's own crate: its seconds beside the build's, the processor seconds, which run of the task, why.
# Usage: own.py <log> <rows.json> <from UTC>
import collections, json, re, statistics as st, sys
from datetime import datetime
sec = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
R = {r['task'].split()[1]: r for r in json.load(open(sys.argv[2])) if r['code'] and 0 < r['n'] < 10 and r['task'].startswith('standalone S') and r['utc'] >= sys.argv[3]}
rows = []
for line in open(sys.argv[1], errors='replace'):
    if '"step":"build"' not in line: continue
    i = line.rfind('"task":"'); t = line[i + 8:].split('"')[0]
    if t not in R: continue
    r = json.loads(line)
    if not R[t]['take'] <= r['t0'] <= R[t]['utc']: continue
    for u in r.get('units', []):
        if 'test' in u['kind']: rows.append((t, r['t0'], u['crate'], u.get('secs', 0), u.get('why', '')[:40], sec(r['t1']) - sec(r['t0']), len(r['units']), u.get('profile')))
rows.sort(); seen = collections.Counter(); F, L, C, per = [], [], collections.defaultdict(list), collections.Counter()
for t, t0, c, s, why, w, n, p in rows:
    seen[t, c] += 1; (F if seen[t, c] == 1 else L).append(s); C[c].append(s); per[t] += s
print('first of a crate in a task', len(F), round(sum(F)), 'median', st.median(F), '; again', len(L), round(sum(L)), 'median', st.median(L))
print('a task: median', round(st.median(per.values()), 1), 'most', [(k, round(v)) for k, v in per.most_common(8)], 'of', len(per), 'sum', round(sum(per.values())))
print('alone in its build', sum(1 for r in rows if r[6] == 1), 'median seconds', st.median([r[3] for r in rows if r[6] == 1]))
for c, v in sorted(C.items(), key=lambda x: -sum(x[1]))[:20]: print(f'| {c} | {len(v)} | {st.median(v):.1f} | {max(v):.1f} | {sum(v):.0f} |')

W = collections.defaultdict(list); seen.clear()
for t, t0, c, s, why, w, n, p in rows:
    seen[t, c] += 1
    if seen[t, c] == 1: W[re.sub(' .*', '', why) if why.startswith(('file', 'dep')) else why].append(s)
print('why the first:', {k: (len(v), round(sum(v)), round(st.median(v), 1)) for k, v in W.items()})
print('day, why, tree:')
D = collections.defaultdict(list); seen.clear()
for t, t0, c, s, why, w, n, p in rows:
    seen[t, c] += 1
    if seen[t, c] == 1 and not why.startswith(('dep', 'file')): print('  ', t0[5:16], t, R[t]['tree'][-3:], c, round(s), why, p)
