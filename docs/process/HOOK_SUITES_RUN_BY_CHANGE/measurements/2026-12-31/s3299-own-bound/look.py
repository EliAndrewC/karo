# S3299: counts, since a start, the hook-suite runs killed at a bound, and those of them whose next green run took over half as long
# as the killed one had (a slow suite killed, not a hang). ARGS: the start, as the looks give it (an ISO date or time)
import glob, json, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
runs = []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            runs.append((d['t0'], d['t1'], d.get('name', ''), d.get('code')))
from datetime import datetime
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
killed, slow, open_kill, longest = 0, 0, {}, 0.0
for t0, t1, name, code in sorted(runs):
    took = at(t1) - at(t0)
    if code == 124 and t0 >= start:
        killed += 1
        longest = max(longest, took)
        open_kill[name] = took
    elif code == 0 and name in open_kill:
        slow += took > open_kill.pop(name) / 2
print(f'suites killed at a bound: {killed}')
print(f'longest killed run s: {longest:.0f}')
print(f'killed but slow: {slow}')
