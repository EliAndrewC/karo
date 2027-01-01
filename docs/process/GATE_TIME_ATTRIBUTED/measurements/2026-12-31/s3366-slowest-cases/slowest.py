# S3366: of the guard suites and crates' tests that a check of staging ran since a time, how many lines of the event log name no slowest
# case or test, how long the longest such field is, and how many lines have it.
# ARGS: the start.
import glob, json, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1]
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00'))
since = at(start) if len(start) > 10 else at(start + 'T00:00:00Z')
if since.tzinfo is None:
    since = since.replace(tzinfo=timezone.utc)
count = {'suite': [0, 0], 'test': [0, 0]}
widest = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"Phase"' not in line or '"check-tier"' not in line or not ('"suite"' in line or '"test"' in line):
            continue
        d = json.loads(line)
        if d.get('ev') != 'Phase' or d['step'] not in count or at(d['t1']) < since:
            continue
        of = count[d['step']]
        of[0] += 1
        if d.get('slowest'):
            of[1] += 1
            widest = max(widest, len(json.dumps(d['slowest'])))
lines, named = (sum(c[n] for c in count.values()) for n in (0, 1))
print(f'WITHOUT {100 * (lines - named) / max(lines, 1):.1f} percent of {lines} lines')
print(f'WIDEST {widest} characters')
print(f'NAMED {named} lines')
for step, (all_, has) in count.items():
    print(f'{step}: {all_} lines, {has} name their slowest')
