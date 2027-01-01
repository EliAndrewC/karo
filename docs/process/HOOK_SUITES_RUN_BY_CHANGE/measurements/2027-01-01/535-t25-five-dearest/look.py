# 535 T25: since a start (UTC, as the looks give it), the middle times of the green runs of the five suites it changed, added up; their red runs
# in a hundred; and how many green runs there were. ARGS: the start
import glob, json, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = {n: [] for n in ('karo-gate.sh.13', 'karo-gate.sh.8', 'karo-gate.sh.18', 'project-suites.sh', 'project-tools.sh')}
red = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            for name in took:
                if f'"{name}"' in line:
                    d = json.loads(line)
                    if d['t0'] < start:
                        continue
                    if d.get('code') == 0:
                        took[name].append(at(d['t1']) - at(d['t0']))
                    else:
                        red += 1
green = sum(map(len, took.values()))
print(f'green runs: {green}')
print(f'middle green runs added s: {sum(statistics.median(v) for v in took.values() if v):.0f}')
print(f'red runs in a hundred: {100 * red / (green + red) if green + red else 0:.0f}')
print('suites with no green run: ' + (' '.join(n for n in took if not took[n]) or 'none'))
