# 535 T07: counts the commits on staging since a time that change a suite's own files, its guard's script or its guard's own Rust module, and
# what their builders would wait for those suites: by each suite's middle green run in the event log, 4 at once; apart from it, the lone runs
# that every time past the bar would bring, and those that a time past it with the load taken out would (its fastest run stands for that). Then the minutes a repair of a red promotion holds a tree, from its brief to its hand-in.
# ARGS: the start and, if any, the end (2026-12-30T17:40:00Z).
import collections, glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start, end = (sys.argv[1:3] + ['9999'])[:2]
git = lambda *a: subprocess.run(['git', *a], capture_output=True, text=True).stdout
common = git('rev-parse', '--path-format=absolute', '--git-common-dir').strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
LAUNCHERS = {'karo-gate'}  # 28 other suites name it, and it has 24 shards: shared, so it owes none
suites = [os.path.basename(p)[5:-3] for p in glob.glob('tests/hooks/test-*.sh')]
CASES = {'sync-with-main-cases.land.sh': 'sync-with-main', 'sync-with-main-cases.sync.sh': 'sync-with-main', 'karo-gate-fakes.sh': 'karo-gate.5'}
listed = {l.split()[0]: float(l.split()[1]) for l in open('tests/hooks/slow-suites.txt') if l.strip() and l[0] != '#'}


def owed(paths):
    out = set()
    for p in paths:
        base = os.path.basename(p)
        for s in suites:
            stem = re.sub(r'\.\d+$', '', s)
            word = re.sub('_hooks$', '', stem.replace('-', '_'))
            if (p == f'tests/hooks/test-{s}.sh' or CASES.get(base) == s or p.startswith(('scripts/', 'tests/hooks/')) and base == stem + '.sh' and stem not in LAUNCHERS
                    or p.startswith('rust/guard/') and p.endswith('.rs') and 'tests' not in p and re.search(f'/guards/{word}(_hooks)?(\\.rs$|/)', p)):
                out.add(s)
    return out


took = collections.defaultdict(list)
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            if d.get('code') == 0 and d.get('name'):
                took[re.sub(r'\.sh', '', d['name'])].append(at(d['t1']) - at(d['t0']))
mid = {n: statistics.median(v) for n, v in took.items()}
commits = owing = 0
suite_s, waits, alone, calm = 0.0, [], 0.0, 0.0
least = {n: min(v) for n, v in took.items()}
for part in git('log', '--no-merges', f'--since={start}', f'--until={end}' if end != '9999' else '--all-match', '--name-only', '--no-renames', '--format=%x01%H', 'staging').split('\x01')[1:]:
    commits += 1
    jobs = [mid.get(s, 0) for s in owed(part.split('\n')[1:])]
    if not jobs:
        continue
    owing += 1
    names = owed(part.split('\n')[1:])
    alone += sum(mid.get(s, 0) for s in names if mid.get(s, 0) > max(20.0, listed.get(s, 0)))
    calm += sum(mid.get(s, 0) for s in names if least.get(s, 0) > max(20.0, listed.get(s, 0)) + 0.1)
    suite_s += sum(jobs)
    waits.append(max(max(jobs), sum(jobs) / 4))
days = (min(at(end) if end != '9999' else datetime.now().timestamp(), datetime.now().timestamp()) - at(start)) / 86400
print(f'days: {days:.2f}; commits: {commits}, owing a suite: {owing}; suite minutes: {suite_s / 60:.0f}')
print(f'minutes waited for the first runs, each once: {sum(waits) / 60:.0f}, a day {sum(waits) / 60 / days:.0f}; for lone runs, load left in: {alone / 60:.0f}, load taken out: {calm / 60:.0f}')
print(f'first runs: the middle commit {statistics.median(waits) / 60:.1f}, the longest {max(waits) / 60:.1f}')
from_, held = {}, []
for line in open(common + '/builder-pool.log', errors='replace'):
    if 'main r' not in line:
        continue
    d = json.loads(line)
    if not start <= d['utc'] <= end or not re.fullmatch(r'main r\d+', d.get('detail') or ''):
        continue
    if d['event'] == 'brief':
        from_.setdefault(d['detail'], d['utc'])
    elif d['event'] == 'done' and d['detail'] in from_:
        held.append((at(d['utc']) - at(from_.pop(d['detail']))) / 60)
print(f'repairs handed in: {len(held)}; minutes from brief to hand-in: middle {statistics.median(held):.1f}, mean {statistics.mean(held):.1f}')
