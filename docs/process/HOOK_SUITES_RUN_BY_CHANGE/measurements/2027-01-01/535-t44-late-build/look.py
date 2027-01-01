# 535 T44: since a start (UTC, as the looks give it), the green runs of the project-tools suite, their middle time, and its red runs in a hundred.
# ARGS: the start
import glob, json, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took, red = [], 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"project-tools.sh"' in line:
            d = json.loads(line)
            if d['t0'] < start:
                continue
            if d.get('code') == 0:
                took.append(at(d['t1']) - at(d['t0']))
            else:
                red += 1
print(f'green runs: {len(took)}')
print(f'middle green run s: {statistics.median(took) if took else 0:.0f}')
print(f'red runs in a hundred: {100 * red / (len(took) + red) if took or red else 0:.0f}')
