# 535 T08: what the suites that make builder-checks runs cost builders a day: the seconds waited while the step stood, by the event log, over the
# share of a day's builder-checks that fell in those hours, since the step stood for some hours only. ARGS: each stretch as <start> <end>.
import glob, json, subprocess, sys
from datetime import datetime
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
spans = list(zip(sys.argv[1::2], sys.argv[2::2]))
suites, checks = {}, {}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"make":"builder-checks"' not in line or '"step":"' not in line: continue
        d = json.loads(line)
        if d.get('ev') != 'Phase' or not d.get('run'): continue
        if d['step'] == 'suites': suites[d['t0'], d['run']] = at(d['t1']) - at(d['t0'])
        elif d['step'] == 'tool-start': checks.setdefault(d['run'], d['t0'])
days = {}
for t in checks.values(): days[t[:10]] = days.get(t[:10], 0) + 1
whole = [n for d, n in sorted(days.items())[-5:-1]]
mean = sum(whole) / len(whole)
print('builder-checks a day, the last four whole days:', whole)
for a, b in spans:
    took = [s for (t, _), s in suites.items() if a <= t < b]
    n = sum(a <= t < b for t in checks.values())
    print(f'{a} to {b}: {len(took)} runs, {sum(took) / 60:.1f} minutes, {n} builder-checks; a day of {mean:.0f}: {sum(took) / 60 * mean / max(1, n):.0f} minutes')
