# 535 T08: weighs each suite's own bar on the event log's green suite runs: the suites it would refuse by their fastest run, and how many single
# runs, load and all, are past it though the same suite also ran within it.
# ARGS: the start (an ISO time). Run in a tree of the repository.
import collections, glob, json, subprocess, sys
from datetime import datetime
start = sys.argv[1]
out = lambda *a: subprocess.run(a, capture_output=True, text=True).stdout
common = out('git', 'rev-parse', '--path-format=absolute', '--git-common-dir').strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
sums = dict(l.split(' ') for l in out('bash', 'tests/hooks/expected-suites.sh', 'sums').splitlines())
bar = {j: max(3 * float(s), float(s) + 1) for j, s in sums.items()}
listed = {l.split()[0]: float(l.split()[1]) for l in open('tests/hooks/slow-suites.txt') if l.strip() and l[0] != '#'}
limit = {j: max(b, listed.get(j, 0)) for j, b in bar.items()}
runs, seen = collections.defaultdict(list), set()
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' not in line: continue
        d = json.loads(line)
        key = (d['t0'], d.get('name'), d.get('run'))
        if d['t0'] < start or key in seen or not d.get('name') or d.get('code') != 0: continue
        seen.add(key)
        job = d['name'].replace('.sh.', '.').removesuffix('.sh')
        runs[job].append(at(d['t1']) - at(d['t0']))
known = {j: v for j, v in runs.items() if j in limit}
least = {j: min(v) for j, v in known.items()}
past = {j: t for j, t in least.items() if t > limit[j]}
n = sum(map(len, known.values()))
over = sum(t > limit[j] for j, v in known.items() for t in v)
busy = sum(t > limit[j] for j, v in known.items() for t in v if least[j] <= limit[j])
print(f'suites with a limit: {len(limit)}, listed {len(listed)}, run since: {len(known)}, green runs: {n}')
print(f'names in the log with no limit: {sorted(set(runs) - set(limit))}')
print(f'past the bar itself by the fastest run: {sum(least[j] > bar[j] for j in least)}')
print(f'past their limit by the fastest run: {len(past)}')
print(f'green runs past their limit, load and all: {over}, of them of a suite that also ran within it: {busy}')
for k in (2, 3, 4):
    print(f'  with the time divided by {k}: {sum(t / k > limit[j] for j, v in known.items() for t in v)}')
for j in sorted(past, key=past.get, reverse=True):
    print(f'{j}\tleast {past[j]:.1f}\tlimit {limit[j]:.1f}\tbar {bar[j]:.1f}\truns {len(known[j])}\t{"listed" if j in listed else ""}')
