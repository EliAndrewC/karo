# 535 T14: since a start (UTC, as the looks give it), the middle times of the green runs of the third group's ten suites, added up; the cases of
# cases.tsv taken out whose holder is no longer in the tree; and how many green runs there were. ARGS: the start
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = {n: [] for n in ('karo-gate.sh.4', 'karo-gate.sh.21', 'karo-gate.sh.23', 'karo-hook.sh', 'review-round-hooks.sh', 'idle-tests-hooks.sh',
                       'builder-brief-hooks.sh', 'discard-hooks.sh', 'measure-hooks.sh', 'builder-confine-hooks.sh')}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            for name in took:
                if f'"{name}"' in line and d.get('code') == 0 and d['t0'] >= start:
                    took[name].append(at(d['t1']) - at(d['t0']))
lost = 0
for row in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cases.tsv')).read().splitlines()[1:]:
    _, _, _, state, held, names, _ = row.split('\t')
    if state != 'out':
        continue
    rust = held.endswith('.rs')
    file = held if rust else f'tests/hooks/test-{held}.sh'
    text = open(file).read() if os.path.exists(file) else ''
    for name in names.split('; '):
        name = name.replace("'", "'\\''") if not rust and name not in text else name
        lost += not (re.search(rf'\bfn {name}\b', text) if rust else name in text)
print(f'green runs: {sum(map(len, took.values()))}')
print(f'middle green runs added s: {sum(statistics.median(v) for v in took.values() if v):.0f}')
print(f'cases with no holder: {lost}')
