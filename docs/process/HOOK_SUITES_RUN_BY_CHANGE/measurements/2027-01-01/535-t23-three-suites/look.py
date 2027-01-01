# 535 T23: since a start (UTC, as the looks give it), the middle times of the green runs of parts.3 and land-tooling, added up; how many checks
# the two suites have fewer than they had on 2027-01-01 (104 and 61); and how many green runs there were. ARGS: the start
import glob, json, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = {'parts.sh.3': [], 'land-tooling.sh': []}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            for name in took:
                if f'"{name}"' in line and d.get('code') == 0 and d['t0'] >= start:
                    took[name].append(at(d['t1']) - at(d['t0']))
# the checks as lines of the file: the one of parts.3 in a loop stands once for its two
had = {'parts.3': (r'^ *check(_new)? "', 103), 'land-tooling': (r'(?:^|; )ok "', 61)}
fewer = sum(max(0, n - len(re.findall(p, open(f'tests/hooks/test-{s}.sh').read(), re.M))) for s, (p, n) in had.items())
print(f'green runs: {sum(map(len, took.values()))}')
print(f'middle green runs added s: {sum(statistics.median(v) for v in took.values() if v):.0f}')
print(f'checks fewer: {fewer}')
