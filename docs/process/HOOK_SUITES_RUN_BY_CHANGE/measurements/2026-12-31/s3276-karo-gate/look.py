# S3276: since a start (UTC, as the looks give it), the middle time of the green runs of test-karo-gate.5.sh and .6.sh, the dearer of the two;
# and the rows of cases.tsv whose real launch is no longer a case of its suite. ARGS: the start
import glob, json, os, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = {'karo-gate.sh.5': [], 'karo-gate.sh.6': []}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"karo-gate.sh.' in line:
            d = json.loads(line)
            if d.get('name') in took and d.get('code') == 0 and d['t0'] >= start:
                took[d['name']].append(at(d['t1']) - at(d['t0']))
lost = 0
for line in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cases.tsv')).read().splitlines()[1:]:
    suite, _, _, _, stays = line.split('\t')
    lost += not os.path.exists(suite) or f'"{stays}"' not in open(suite).read()
print('green runs: ' + ' '.join(str(len(t)) for t in took.values()))
print(f'dearer middle green run s: {max(statistics.median(t) if t else 0 for t in took.values()):.0f}')
print(f'cases with no real launch: {lost}')
