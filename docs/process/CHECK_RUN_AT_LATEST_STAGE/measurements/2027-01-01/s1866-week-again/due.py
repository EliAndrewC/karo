# Which compiled units of the small changes were due to the task's own commit, and which to a base moved below them or to nothing kept: a unit
# is the task's own where its crate, or a crate under it by cargo metadata, is one the commit changed. Usage: due.py <log> <rows.json> <tree> <from UTC>
import collections, functools, json, os, subprocess, sys
from datetime import datetime
sec = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
log, rows, tree, since = sys.argv[1:5]
R = {r['task'].split()[1]: r for r in json.load(open(rows)) if r['code'] and 0 < r['n'] < 10 and r['task'].startswith('standalone S') and r['utc'] >= since}
meta = json.loads(subprocess.run(['cargo', 'metadata', '--offline', '--no-deps', '--format-version', '1'], cwd=tree + '/rust', capture_output=True, text=True).stdout)
P = {p['name'].replace('-', '_'): p for p in meta['packages']}
at = {os.path.dirname(os.path.relpath(p['manifest_path'], tree)): n for n, p in P.items()}
below = {n: {d['name'].replace('-', '_') for d in p['dependencies'] if d['name'].replace('-', '_') in P} for n, p in P.items()}
@functools.cache
def under(n):
    got, todo = {n}, [n]
    while todo:
        for d in below.get(todo.pop(), ()):
            if d not in got: got.add(d); todo.append(d)
    return got
def changed(c):
    out = set()
    for f in subprocess.run(['git', '-C', tree, 'show', '--format=', '--name-only', c], capture_output=True, text=True).stdout.split('\n'):
        d = os.path.dirname(f)
        while d and d not in at: d = os.path.dirname(d)
        if d: out.add(at[d])
    return out
T = collections.defaultdict(lambda: collections.Counter()); names = collections.Counter(); unknown = collections.Counter(); ch = {}
for line in open(log, errors='replace'):
    if '"step":"build"' not in line: continue
    i = line.rfind('"task":"'); t = line[i + 8:].split('"')[0]
    if t not in R: continue
    r = json.loads(line)
    if not R[t]['take'] <= r['t0'] <= R[t]['utc'] or 'units' not in r: continue
    if t not in ch: ch[t] = changed(R[t]['commit'])
    for u in r['units']:
        n = u['crate']; s = u.get('secs', 0)
        if n not in P: unknown[n] += s
        k = 'its own' if n in ch[t] else 'above its own' if under(n) & ch[t] else 'neither'
        k += ', from the cache' if u.get('served') else ''
        k += ', test program' if 'test' in u['kind'] else ', library'
        T[t][k] += s; T[t]['units ' + k] += 1
        if k.startswith('neither') and not u.get('served'): names[n + ' ' + u['kind'].split('-')[0]] += s
tot = collections.Counter(); has = collections.Counter()
for c in T.values():
    for k, v in c.items(): tot[k] += v; has[k] += 1
print(len(T), 'tasks; seconds of units, number, tasks')
for k, v in tot.most_common():
    if not k.startswith('units'): print(f"| {k} | {v:.0f} | {tot['units ' + k]} | {has[k]} |")
print('not in the manifest now', unknown.most_common(5)); print('neither, most:', [(k, round(v)) for k, v in names.most_common(12)])
for t, c in sorted(T.items(), key=lambda x: -x[1]['neither, library'])[:12]: print(t, sorted(ch[t])[:4], {k: round(v) for k, v in c.items() if k.startswith('neither')})
