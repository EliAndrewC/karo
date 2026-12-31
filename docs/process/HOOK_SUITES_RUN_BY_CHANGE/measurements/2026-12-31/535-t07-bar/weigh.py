# 535 T07: weighs the bar of 20 s on the event log's suite runs: how many suites it names by their middle green run, how many by their
# least, and how often one run would name a suite that has passed under the bar in the same days, so only because the machine was busy.
# ARGS: the start (an ISO date or time) and, if another, the bar in seconds.
import collections, glob, json, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
bar = float(sys.argv[2]) if len(sys.argv) > 2 else 20.0
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
green, red, seen = collections.defaultdict(list), 0, set()
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' not in line:
            continue
        d = json.loads(line)
        key = (d['t0'], d.get('name'), d.get('run'))
        if d['t0'] < start or key in seen or not d.get('name'):
            continue
        seen.add(key)
        if d.get('code') == 0:
            green[d['name']].append(at(d['t1']) - at(d['t0']))
        else:
            red += 1
runs = sum(map(len, green.values()))
mid = {n: statistics.median(v) for n, v in green.items()}
least = {n: min(v) for n, v in green.items()}
past = sum(t > bar for v in green.values() for t in v)
busy = sum(t > bar for n, v in green.items() if least[n] <= bar for t in v)
print(f'suites timed: {len(green)}, green runs: {runs}, red runs: {red}')
print(f'suites past the bar by their middle run: {sum(m > bar for m in mid.values())}')
print(f'suites past the bar by their least run: {sum(m > bar for m in least.values())}')
print(f'green runs past the bar: {past}, of them of a suite that also ran within it: {busy}')
for n in sorted(mid, key=mid.get, reverse=True):
    if least[n] > bar:
        print(f'{n}\tleast {least[n]:.1f}\tmiddle {mid[n]:.1f}\truns {len(green[n])}')
