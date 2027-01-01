# 537 T10: the hours the log books to the watchdog's commands before they began, how many filings it made, and the usual start of a
# filing made by hand, all since a time, by the event log.
# ARGS: the start.
import glob, json, statistics, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1]
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00'))
from_ = at(start) if len(start) > 10 else at(start + 'T00:00:00Z')
if from_.tzinfo is None:
    from_ = from_.replace(tzinfo=timezone.utc)
watched, whole, hand = [], [], []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"Phase"' not in line or not ('"task-add:start"' in line or '"run"' in line):
            continue
        d = json.loads(line)
        # by its end: a start booked too early would else fall before the time asked
        if d.get('ev') != 'Phase' or at(d['t1']) < from_:
            continue
        s = (at(d['t1']) - at(d['t0'])).total_seconds()
        if d['step'] == 'task-add:start' and d.get('make') in ('watchdog', 'task-add'):
            (watched if d['make'] == 'watchdog' else hand).append(s)
        elif d['step'] == 'run' and d.get('make') == 'watchdog':
            whole.append(s)
print(f'HOURS {(sum(watched) + sum(whole)) / 3600:.2f} (filings {sum(watched) / 3600:.2f}, the watch itself {sum(whole) / 3600:.2f})')
print(f'FILINGS {len(watched)}')
print(f'BY HAND {len(hand)}, the median start {statistics.median(hand) if hand else 0:.3f} s')
