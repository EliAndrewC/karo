# 535 T08: how the refusal of a suite past its bar goes since a time: the suites a builder's tree last left past the bar, those refused and then
# within it on the same content, which a busy machine refused, and the runs of the step. By `builder-suites` of the trees touched since, and
# the event log. ARGS: the start.
import glob, json, os, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1] if 'T' in sys.argv[1] else sys.argv[1] + 'T00:00:00Z'
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
left = wrong = 0
for f in glob.glob(common + '/worktrees/*/builder-suites'):
    if os.path.getmtime(f) < at(start):
        continue
    last, past = {}, set()
    for job, content, _, _, word in (l.split() for l in open(f) if len(l.split()) == 5):
        wrong += word == 'within' and (job, content) in past
        past.add((job, content)) if word == 'past' else past.discard((job, content))
        last[job] = word
    left += sum(w == 'past' for w in last.values())
runs = set()
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suites"' in line:
            d = json.loads(line)
            if d.get('make') == 'builder-checks' and at(d['t0']) >= at(start):
                runs.add((d['t0'], d.get('run')))
print(f'suites left past their bar: {left}')
print(f'refused, then within the bar on the same content: {wrong}')
print(f'runs of the step: {len(runs)}')
