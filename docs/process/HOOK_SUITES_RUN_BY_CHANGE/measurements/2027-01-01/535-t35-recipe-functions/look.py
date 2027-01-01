# 535 T35: since a start (UTC, as the looks give it), the middle time of the green runs of parts.3; how many checks it has fewer than at the
# hand-in on 2027-01-01, as lines of the file; and how many green runs there were. ARGS: the start
import glob, json, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"parts.sh.3"' in line:
            d = json.loads(line)
            if d.get('code') == 0 and d['t0'] >= start:
                took.append(at(d['t1']) - at(d['t0']))
checks = len(re.findall(r'^ *check(?:_new)? "', open('tests/hooks/test-parts.3.sh').read(), re.M))
print(f'green runs: {len(took)}')
print(f'middle green run s: {statistics.median(took) if took else 0:.0f}')
print(f'checks fewer: {max(0, 113 - checks)}')
