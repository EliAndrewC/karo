# S3663: of the libraries that build and tool-build lines say were made since a time, how many have no unit or no seconds, how many lines
# give one unit to two different crates, and how many of the check tree's lines name every library's unit.
# ARGS: the start.
import glob, json, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1]
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00'))
since = at(start) if len(start) > 10 else at(start + 'T00:00:00Z')
if since.tzinfo is None:
    since = since.replace(tzinfo=timezone.utc)
made = without = untimed = lines = twice = whole = check = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"units"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get('ev') != 'Phase' or d.get('step') not in ('build', 'tool-build') or at(d['t1']) < since:
            continue
        libs = [u for u in d['units'] if u.get('made') is not False and u['kind'].startswith('lib')]
        if not libs:
            continue
        lines += 1
        made += len(libs)
        bare = sum('unit' not in u for u in libs)
        without += bare
        untimed += sum('unit' in u and 'secs' not in u for u in libs)
        of = {}
        for u in libs:
            if 'unit' in u:
                of.setdefault(u['unit'], set()).add(u['crate'])
        twice += any(len(c) > 1 for c in of.values())
        if d.get('clone', '').endswith('/check'):
            check += 1
            whole += bare == 0
print(f'WITHOUT {100 * without / max(made, 1):.1f} percent: {without} of {made} libraries have no unit')
print(f'UNTIMED {untimed} libraries have a unit and no seconds')
print(f'SHARED {twice} of {lines} lines give one unit to two crates')
print(f'WHOLE {whole} of the check tree\'s {check} lines name every library\'s unit')
