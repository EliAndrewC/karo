# 535 T04: since a start (UTC, as the looks give it), the middle time of the sync-with-main suite's green runs; the cases of cases.tsv whose
# test, or case that stays, is no longer in the tree; and how often `make suite-lines` ran. ARGS: the start
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"sync-with-main.sh"' in line:
            d = json.loads(line)
            if d.get('code') == 0 and d['t0'] >= start:
                took.append(at(d['t1']) - at(d['t0']))
shell = ''.join(open(f).read() for f in glob.glob('tests/hooks/sync-with-main-cases.*.sh'))
lost = 0
for line in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cases.tsv')).read().splitlines()[1:]:
    _, _, held, names, _ = line.split('\t')
    for name in names.split():
        if name == '-':
            continue
        text, form = (shell, rf'^{name}\(\)') if held == 'stays' else (open(held).read() if os.path.exists(held) else '', rf'\bfn {name}\b')
        lost += not re.search(form, text, re.M)
timed = 0
for line in open(common + '/tool-usage.jsonl', errors='replace'):
    if '"suite-lines"' in line:
        timed += json.loads(line)['utc'] >= start
print(f'green runs: {len(took)}')
print(f'middle green run s: {statistics.median(took) if took else 0:.0f}')
print(f'cases with no holder: {lost}')
print(f'suite-lines runs: {timed}')
