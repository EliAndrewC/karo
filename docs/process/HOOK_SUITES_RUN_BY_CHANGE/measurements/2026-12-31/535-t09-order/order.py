# 535 T09: orders the guard suites past a bar by the seconds they cost promotion: the suite runs of the event log since a start, with each
# suite's least and middle green time, its runs by the correctness tier, and the hours a day that go if it comes down to the bar at the same load.
# ARGS: the start (an ISO time) and, if another, the bar in seconds.
import collections, glob, json, statistics, subprocess, sys
from datetime import datetime
start, bar = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 5.0
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
rows, seen = collections.defaultdict(list), set()
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' not in line: continue
        d = json.loads(line); key = (d['t0'], d.get('name'), d.get('run'))
        if d['t0'] < start or key in seen or not d.get('name'): continue
        seen.add(key); rows[d['name']].append((d, at(d['t1']) - at(d['t0'])))
days = (max(at(d['t1']) for v in rows.values() for d, _ in v) - at(start)) / 86400
out = []
for n, v in rows.items():
    green = [s for d, s in v if d.get('code') == 0]
    if not green: continue
    least, mid = min(green), statistics.median(green)
    # the same load slows the bar as it slows the suite: the share of the middle run past the bar is that of the least
    saved = mid * max(0, 1 - bar / least) * len(v) / days / 3600
    out.append((saved, n.replace('.sh', ''), least, mid, len(v), len(v) - len(green)))
print(f'days {days:.2f}, suites {len(out)}, past {bar:g} s by their least green run: {sum(o[2] > bar for o in out)}')
print('suite\tleast\tmiddle\truns\tred\tsaved_h_a_day')
for o in sorted(out, reverse=True):
    if o[2] > bar: print(f'{o[1]}\t{o[2]:.1f}\t{o[3]:.1f}\t{o[4]}\t{o[5]}\t{o[0]:.2f}')
# the three figures of this task's look
print(f'least green seconds of all suites together: {sum(o[2] for o in out):.0f}')
print(f'red runs in a hundred: {100 * sum(o[5] for o in out) / max(1, sum(o[4] for o in out)):.1f}')
print(f'suites timed: {len(out)}')
