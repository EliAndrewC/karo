# 535 T07: what the suites that make builder-checks runs cost builders since a time, by the event log: the runs of that step, the minutes
# builders waited for them a day, and how many ended red.
# ARGS: the start.
import glob, json, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1]
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00'))
from_ = at(start) if len(start) > 10 else at(start + 'T00:00:00Z')
seen, minutes, red = set(), 0.0, 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suites"' not in line:
            continue
        d = json.loads(line)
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
# The event log holds the step whole; each suite's own seconds are the lines of `builder-suites` in each tree's git directory.
if minutes / days > 58:
    slow = {}
    for f in glob.glob(common + '/worktrees/*/builder-suites'):
        for line in open(f, errors='replace'):
            w = line.split()
            if len(w) == 5:
                slow[w[0]] = max(slow.get(w[0], 0.0), float(w[2]))
    for name, secs in sorted(slow.items(), key=lambda kv: -kv[1])[:5]:
        print(f'SLOW SUITE for feature 535: test-{name}.sh {secs:.0f} s at its slowest in a builder tree')
