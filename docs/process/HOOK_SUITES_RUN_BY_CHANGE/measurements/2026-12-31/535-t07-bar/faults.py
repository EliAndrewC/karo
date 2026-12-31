# 535 T07: finds, among the promotions of a time, each suite red there whose own files, guard's script or guard's own Rust module the
# promotion held a change of: a red that the builder's own run of the suite would have met first.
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


develop, reds, runs, every = {}, [], 0, collections.defaultdict(set)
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
        red = {re.sub(r'\.sh', '', s) for m in re.findall(r'hooks-test FAILED: ([^\x1b\n]*)', text) for s in m.split() if '.sh' in s}
        runs += 1
        every[d['id']] |= red
        if not red:
            continue
        base = git('merge-base', develop[d['id']], d['snapshot']).strip()
        own = owed(git('diff', '--name-only', '--no-renames', base, d['snapshot']).split())
        for s in sorted(red & own):
            reds.append((d['id'], s))
        print(d['id'], d.get('repair') or '-', 'red:', *sorted(red), '| own files changed:', *(sorted(red & own) or ['none']))
met = {i for i, _ in reds}
spared = {i for i in met if all((i, s) in reds for s in every[i])}
print(f'promotion runs: {runs}; reds of a suite whose own files changed: {len(set(reds))}, suites: {len({s for _, s in reds})}')
print(f'promotions red so: {len(met)}, for such suites alone: {len(spared)}; red so of 100 runs: {100 * len(met) / max(runs, 1):.1f}')
