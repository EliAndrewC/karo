# Each builder step's processor time and wall time with 0-2, 5-6 and 11-13 code builders, from the lines that hold `cpu` (S2558), by power limit.
# Made from ../../2026-12-28/s2551-steps-by-load/steps_by_load.py: the same groups, the same steps, a new window; its whole-task part is left out.
# python3 -I quiet_processor_time.py    (reads /diagram/.git/l7r-events and the row file of the tree it stands in)
import json, glob, os, bisect, collections as C, statistics as st, datetime as D
FROM, TO = '2026-12-28T17:13:11', '2026-12-29T18:56'  # S2558 on develop; the last line of the logs
EV = '/diagram/.git/l7r-events/'
def ts(s): return D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def lines(fs, *words):
    for f in fs:
        if os.path.getmtime(f) < ts(FROM + 'Z'): continue
        for l in open(f):
            if all(w in l for w in words):
                try: yield json.loads(l)
                except ValueError: pass
M = sorted((ts(r['utc']), len((r.get('kinds') or {}).get('code', {})), r['load1'], r.get('cpu_ghz'), r.get('cpu_limit_w'), r['utc'])
           for r in lines(glob.glob(EV + 'samples/mem-samples*.jsonl')) if FROM <= r['utc'] < TO)
T = [m[0] for m in M]
def during(a, b): return M[bisect.bisect_left(T, a - 10):bisect.bisect_right(T, b + 10)]
def band(v):
    if not v: return None
    n = st.mean(x[1] for x in v)
    return 'quiet' if n <= 2.4 else 'six' if 4.5 <= n <= 6.5 else 'twelve' if 11 <= n <= 13.5 else None
def limit(v):  # 17.5 or 25 where every sample of the line's time stood at it or was let past it for a moment (over 30 W)
    w = [x[4] for x in v if x[4]]
    low = {x for x in w if x <= 30}
    return low.pop() if len(low) == 1 and low <= {17.5, 25.0} else None
med = lambda v: st.median(v) if v else None
f = lambda x: '-' if x is None else f'{x:.2f}' if x < 10 else f'{x:.1f}'
B = ('quiet', 'six', 'twelve')

print('STRETCHES of 0 to 2 code builders over 2 minutes: from, to, minutes, middle load, middle GHz, samples at each limit in W')
i = 0
while i < len(M):
    j = i
    while j + 1 < len(M) and (M[j + 1][1] <= 2) == (M[i][1] <= 2): j += 1
    s = M[i:j + 1]
    if M[i][1] <= 2 and s[-1][0] - s[0][0] > 120:
        print(' ', s[0][5][5:16], s[-1][5][5:16], round((s[-1][0] - s[0][0]) / 60), f(med([x[2] for x in s])), f(med([x[3] for x in s if x[3]])), dict(C.Counter(x[4] for x in s).most_common(3)))
    i = j + 1
print('\nsamples: count, middle load, middle GHz')
for b in B:
    s = [m for m in M if band([m]) == b]
    print(' ', b, len(s), f(med([m[2] for m in s])), f(med([m[3] for m in s if m[3]])), {w: (len(g), f(med(g))) for w in (17.5, 25.0) for g in [[m[3] for m in s if m[4] == w and m[3]]]})

new = lambda: C.defaultdict(lambda: C.defaultdict(list))
S, P, G, U, FIRST, without = new(), new(), new(), new(), C.Counter(), C.Counter()
for r in lines(glob.glob(EV + '*.jsonl'), '"Phase"'):
    if not FROM <= r.get('t', '') < TO or 't0' not in r or 't1' not in r or r.get('make') not in ('builder-checks', 'builder-done', 'rust-test', 'check-tier', 'decide'): continue
    a, b = ts(r['t0']), ts(r['t1']); v = during(a, b); k = band(v)
    if not k: continue
    q = f"{r['make']}: {r['step']}"
    if r['step'] in ('end', 'found', 'ready') and r.get('code') != 0: continue
    if 'cpu' not in r:
        if r['step'] in ('build', 'test', 'shared-build'): without[k] += 1
        continue
    x = (b - a, r['cpu'], st.mean(m[2] for m in v)); S[q][k].append(x)
    if k == 'quiet' and r['t'] < '2026-12-28T17:50:03': FIRST[q] += 1
    if limit(v): P[q][(k, limit(v))].append(x)
    if r['step'] == 'build' and r.get('compiled') and r.get('code') == 0:
        u = [u for u in r.get('units') or [] if not u.get('served')]
        if len(r.get('crates') or []) == 1: G['build of one crate, something compiled'][k].append(x)
        if len(u) == 1 and u[0].get('content') and 'secs' in u[0]:
            G['build that compiled one unit alone'][k].append(x)
            U[(u[0]['crate'], u[0]['kind'], u[0]['profile'], tuple(u[0]['features']), u[0]['content'])][k].append(x)
print('\nbuild, test and shared-build lines without cpu (clones on older code), left out:', dict(without))

rows = {}
for r in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..'] * 6, 'rust/gate/crates/checks/builder-steps.json')))['steps']:
    l = r.get('logged') or [r['step']]  # a row of several lines states their sum: taken where the first line holds the others, as `keep` does `keep:list`
    if r.get('should') is not None and all(x.startswith(l[0]) for x in l): rows[l[0]] = r['should']
w, c = (lambda v: med([x[0] for x in v])), (lambda v: med([x[1] for x in v]))
print('\nEACH STEP, 10 quiet runs or more: runs q/6/12 (of the quiet, in the first stretch) | quiet processor (wall) | six | twelve | quiet at 25 W | quiet at 17.5 W | quiet, load under 8 | should | waited')
def row(n, Z, L):
    cell = lambda v: '-' if len(v) < 5 else f'{f(c(v))} ({f(w(v))}) {len(v)}'
    q = Z['quiet']; slow = [x for x in q if x[0] >= 2]
    print(n, '/'.join(str(len(Z[b])) for b in B) + (f' ({FIRST[n]})' if n in S else ''), *(f'{f(c(Z[b]))} ({f(w(Z[b]))})' for b in B), cell(L[('quiet', 25.0)]), cell(L[('quiet', 17.5)]), cell([x for x in q if x[2] < 8]),
          f(rows.get(n.replace(': ', ':', 1))), '-' if n.endswith('shared-build') else f'{sum(x[1] < x[0] / 4 for x in slow)} of {len(slow)}', sep=' | ')
for n in sorted(S, key=lambda n: -(c(S[n]['quiet']) or 0)):
    if len(S[n]['quiet']) >= 10 and max(c(S[n]['quiet']), w(S[n]['quiet'])) >= .05: row(n, S[n], P[n])
print('waited: of the quiet runs of 2 s or more, those whose processor time is under a quarter of the wall. shared-build holds the cache server alone, so it is not judged so')
print('\nCOMPILES')
for n in G: row(n, G[n], C.defaultdict(list))
print('the same unit from the same source: pairs, processor s quiet and busy, ratio; wall s quiet and busy, ratio')
for b in ('six', 'twelve'):
    ks = [k for k in U if U[k]['quiet'] and U[k][b]]
    if len(ks) < 10: print(' ', b, len(ks), 'pairs, too few to tell')
    else:
        cq, cb, wq, wb = (sum(g(U[k][x]) for k in ks) for g in (c, w) for x in ('quiet', b))
        print(' ', b, len(ks), f(cq), f(cb), f(cb / cq), f(wq), f(wb), f(wb / wq))
