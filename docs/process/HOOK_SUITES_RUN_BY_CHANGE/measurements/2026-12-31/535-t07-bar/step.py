# 535 T07: what the suites that make builder-checks runs cost builders since a time, by the event log: the runs of that step, the minutes
# builders waited for them a day, and how many ended red.
# ARGS: the start.
import glob, json, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1]
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00'))
from_ = at(start) if len(start) > 10 else at(start + 'T00:00:00Z')
seen, minutes, red, suites = set(), 0.0, 0, {}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite' not in line:
            continue
        d = json.loads(line)
        if d.get('step') == 'suite' and d.get('make') == 'builder-checks' and at(d['t0']) >= from_:
            suites[d['name'], d['t0']] = (at(d['t1']) - at(d['t0'])).total_seconds() / 60
        if d.get('step') != 'suites':
            continue
        if d.get('make') != 'builder-checks' or at(d['t0']) < from_ or (d['t0'], d.get('run')) in seen:
            continue
        seen.add((d['t0'], d.get('run')))
        minutes += (at(d['t1']) - at(d['t0'])).total_seconds() / 60
        red += d.get('code', 0) != 0
days = max((datetime.now(timezone.utc) - from_).total_seconds() / 86400, 0.01)
print(f'RUNS {len(seen)}')
print(f'RED {red}')
print(f'WAITED {minutes / days:.1f} minutes a day')
# Over the line, the slowest suites are named for feature 535 to make faster. The step stays: a builder always tests the code it changed (the GM, 2027-01-01).
if minutes / days > 58:
    total = {}
    for (name, _), m in suites.items():
        total[name] = total.get(name, 0.0) + m
    for name, m in sorted(total.items(), key=lambda kv: -kv[1])[:5]:
        print(f'SLOW SUITE for feature 535: {name} {m / days:.1f} minutes a day')
    if not total:
        print('SLOW SUITE for feature 535: no line a suite in builder-checks runs; read tests/hooks/slow-suites.txt')
