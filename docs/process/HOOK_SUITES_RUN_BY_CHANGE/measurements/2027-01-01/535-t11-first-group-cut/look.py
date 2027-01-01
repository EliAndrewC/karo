# 535 T11: since a start (UTC, as the looks give it), the middle times of the green runs of the four cut guard suites, added up; the cases
# 535 T10's map moved to Rust whose holder is no longer in the tree; and how many green runs there were. ARGS: the start
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
suites = ('context-cap-hooks', 'finished-run-hooks', 'make-only-hooks', 'escalation-hooks')
took = {f'{s}.sh': [] for s in suites}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            for name in took:
                if f'"{name}"' in line and d.get('code') == 0 and d['t0'] >= start:
                    took[name].append(at(d['t1']) - at(d['t0']))
lost = 0
mapped = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '2026-12-31', '535-t10-first-group', 'cases.tsv')
for row in open(mapped).read().splitlines()[1:]:
    suite, _, _, state, held, names, _ = row.split('\t')
    if state != 'move' or suite not in suites or held == '-':
        continue
    text = open(held).read() if os.path.exists(held) else ''
    for name in names.split('; '):
        lost += not re.search(rf'\bfn {name}\b', text)
print(f'green runs: {sum(map(len, took.values()))}')
print(f'middle green runs added s: {sum(statistics.median(v) for v in took.values() if v):.1f}')
print(f'moved cases with no holder: {lost}')
