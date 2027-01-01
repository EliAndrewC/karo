# S3704: of the promotions of a time, those red by a suite that a changed file owes its builder because the suite's opening comment names it;
# and how often the work landed on develop since then owed such a suite, with the seconds its runs take (`seconds`).
# ARGS: the start and, if any, the end (2026-12-30T17:40:00Z). It reads the suites as the tree at hand holds them.
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime, timezone
start, end = (sys.argv[1:3] + ['9999'])[:2]
git = lambda *a: subprocess.run(['git', *a], capture_output=True, text=True).stdout
common = git('rev-parse', '--path-format=absolute', '--git-common-dir').strip()
READS = '# Reads every file of: '
LAUNCHER = 'scripts/gates/karo-gate.sh'
named = {}
for path in glob.glob('tests/hooks/test-*.sh'):
    lines = open(path, errors='replace').read().splitlines()[1:]
    opening = lines[:next((n for n, l in enumerate(lines) if not l.startswith('#')), len(lines))]
    words = {w.rstrip('.') for l in opening for w in re.findall(r'[\w./-]+', l) if w.startswith('scripts/') and not w.endswith('/')} - {LAUNCHER}
    whole = {w for l in opening if l.startswith(READS) for w in l[len(READS):].split()}
    named[os.path.basename(path)[5:-3]] = (words, whole)


def owed(paths):
    return {s for s, (files, whole) in named.items() for p in paths if p in files or any(p == w or w.endswith('/') and p.startswith(w) for w in whole)}


# a suite's seconds: the middle of those its builders' runs kept, else its line of the slow list, else its last green at promotion, under load
kept = {}
for f in glob.glob(common + '/worktrees/*/builder-suites'):
    for w in map(str.split, open(f, errors='replace')):
        if len(w) == 5:
            kept.setdefault(w[0], []).append(float(w[2]))
slow = {w[0]: float(w[1]) for w in map(str.split, open('tests/hooks/slow-suites.txt')) if w and w[0] != '#' and len(w) > 2}


def seconds(job):
    if job in kept:
        return statistics.median(kept[job])
    if job in slow:
        return slow[job]
    guard, _, shard = job.partition('.')
    try:
        return float(open(f"{common}/hooks-test/{guard}.sh{'.' + shard if shard else ''}.s").read())
    except (OSError, ValueError):
        return 0.0


develop, runs, met, alone = {}, 0, set(), set()
for line in open(common + '/karo-lane/lane.jsonl'):
    if '"tier"' not in line:
        continue
    d = json.loads(line)
    if d.get('tier') != 'check':
        continue
    if d['event'] == 'snapshot':
        develop[d['id']] = d['develop']
    elif d['event'] == 'run' and start <= d['utc'] <= end and d['id'] in develop and os.path.exists(d['attempt']):
        text = open(d['attempt'], errors='replace').read()
        red = {s.replace('.sh', '', 1) for m in re.findall(r'hooks-test FAILED: ([^\x1b\n]*)', text) for s in m.split()}
        runs += 1
        if not red:
            continue
        base = git('merge-base', develop[d['id']], d['snapshot']).strip()
        hit = red & owed(git('diff', '--name-only', '--no-renames', base, d['snapshot']).split())
        if hit:
            met.add(d['id'])
            if hit == red:
                alone.add(d['id'])
            print(d['id'], 'red by', *sorted(hit), '| and by', *(sorted(red - hit) or ['nothing else']))
works, added, per = 0, 0.0, {}
for work in git('log', 'develop', '--no-merges', f'--since={start}', *([f'--until={end}'] if end != '9999' else []), '--format=%x00%H', '--name-only', '--', 'scripts', 'Makefile').split('\0')[1:]:
    jobs = owed(work.split()[1:])
    if jobs:
        works += 1
        added += max(seconds(j) for j in jobs)
        for j in jobs:
            per[j] = per.get(j, 0) + 1
days = max(((datetime.now(timezone.utc) if end == '9999' else datetime.fromisoformat(end.replace('Z', '+00:00'))) - datetime.fromisoformat(start.replace('Z', '+00:00'))).total_seconds() / 86400, 0.01)
for j, n in sorted(per.items(), key=lambda kv: -kv[1] * seconds(kv[0])):
    print(f'  {j}: owed by {n}, {seconds(j):.0f} s')
print(f'promotion runs: {runs}; red by a named suite: {len(met)}, by such suites alone: {len(alone)}')
print(f'works that owe a named suite: {works}')
print(f'longest of them added: {added / 60 / days:.1f} minutes a day')
