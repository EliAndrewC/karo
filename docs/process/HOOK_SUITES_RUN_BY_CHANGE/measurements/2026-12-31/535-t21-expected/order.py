# 535 T21: the guard suites past their own bar (expected-suites.sh), ordered by the seconds they cost promotion: 535 T09's order.py with each suite's
# own expected time in place of one bar for all. ARGS: the start of the event log's runs (an ISO time) and, if given, `slow`: then it prints the lines of
# slow-suites.txt instead, a suite's least time the lower of its green runs and the line it has.
import collections, glob, json, os, statistics, subprocess, sys
from datetime import datetime
start, slow = sys.argv[1], 'slow' in sys.argv[2:]
git = lambda *a: subprocess.run(['git', 'rev-parse', *a], capture_output=True, text=True).stdout.strip()
here = os.path.join(git('--show-toplevel'), 'tests/hooks')
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
want = {l.split()[0]: float(l.split()[1]) for l in subprocess.run([here + '/expected-suites.sh', 'sums'], capture_output=True, text=True).stdout.splitlines()}
bar = {l.split('\t')[0]: float(l.split('\t')[1]) for l in open(here + '/expected-rates.tsv') if l.startswith('bar-')}
had = {l.split()[0]: l.split(None, 2) for l in open(here + '/slow-suites.txt') if l.strip() and l[0] != '#'}
rows, seen = collections.defaultdict(list), set()
for f in glob.glob(git('--path-format=absolute', '--git-common-dir') + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' not in line: continue
        d = json.loads(line); key = (d['t0'], d.get('name'), d.get('run'))
        if d['t0'] < start or key in seen or not d.get('name'): continue
        seen.add(key); rows[d['name'].replace('.sh', '')].append((d, at(d['t1']) - at(d['t0'])))
days = (max(at(d['t1']) for v in rows.values() for d, _ in v) - at(start)) / 86400
out, never = [], []
for n in sorted(want):
    green = [s for d, s in rows.get(n, []) if d.get('code') == 0]
    if not green: never.append(n); continue
    least = min(green + ([float(had[n][1])] if n in had else []))
    limit = max(bar['bar-times'] * want[n], want[n] + bar['bar-over'])
    mid = statistics.median(green)
    # what can be saved is what stands above its need, at the load of its middle run
    saved = mid * max(0, 1 - want[n] / least) * len(rows[n]) / days / 3600
    out.append((saved, n, want[n], least, mid, len(rows[n]), least > limit))
past = [o for o in out if o[6]]
if slow:
    for o in sorted(past, key=lambda o: o[1]): print(f'{o[1]} {o[3]:.1f} {had[o[1]][2].strip() if o[1] in had else "standing"}')
    sys.exit()
print(f'days {days:.2f}, suites timed {len(out)}, past their own bar {len(past)}, past a flat 5 s {sum(o[3] > 5 for o in out)}, of those within their own {sum(o[3] > 5 and not o[6] for o in out)}')
print('never timed green:', ' '.join(never) or 'none')
print('past 5 s and within their own bar:', ' '.join(f'{o[1]} {o[3]:.1f}' for o in out if o[3] > 5 and not o[6]) or 'none')
print('suite\texpected\tleast\ttimes\tmiddle\truns\tsaved_h_a_day')
for o in sorted(past, reverse=True): print(f'{o[1]}\t{o[2]:.2f}\t{o[3]:.1f}\t{o[3] / max(o[2], 0.01):.0f}\t{o[4]:.1f}\t{o[5]}\t{o[0]:.2f}')
