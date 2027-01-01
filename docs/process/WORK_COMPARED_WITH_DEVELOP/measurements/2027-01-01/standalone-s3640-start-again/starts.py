# PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop
# Which conflicts met at a hand-in a start at staging's tip would have spared, what each took, and which trees would have started on a red
# (S3640). python3 starts.py <.git> <the lane's folder> <since> <until> <out.json>
# A look of the rule: make look-script SCRIPT=<this file> ARGS=<since>
# Reads only: the pool's and the lane's logs, the reflogs of develop, staging and each tree's HEAD, and git merge-tree over the work as it
# stood at the conflict.
import sys, re, json, subprocess, datetime, bisect, collections, os, tempfile, functools
if len(sys.argv) == 2:  # a look of the rule: this repository, from the time given to now, and the figures alone
    G = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
    LANE, SINCE, UNTIL, OUT = G + '/karo-lane', sys.argv[1], datetime.datetime.now(datetime.UTC).strftime('%Y-%m-%dT%H:%M:%SZ'), ''
else: G, LANE, SINCE, UNTIL, OUT = sys.argv[1:6]
TMP = tempfile.TemporaryDirectory()  # what the replay writes goes here, never into the repository
ENV = {**os.environ, 'GIT_OBJECT_DIRECTORY': TMP.name, 'GIT_ALTERNATE_OBJECT_DIRECTORIES': G + '/objects'}
run = lambda *a: subprocess.run(['git', '-C', G, *a], capture_output=True, text=True, errors='replace', env=ENV)
def lines(p):  # a log's whole lines, a torn one left out
    for l in open(p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if isinstance(d, dict) and 'utc' in d and 'event' in d: yield d
git = lambda *a: run(*a).stdout.strip()
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def tips(b): return sorted((int(re.search(r'\{(\d+)', l)[1]), i, l.split()[0]) for i, l in enumerate(reversed(git('reflog', 'show', '--format=%H %gd', '--date=unix', b).splitlines())))
D, S = tips('develop'), tips('staging')
def at(X, t):
    i = bisect.bisect_right([x[0] for x in X], t) - 1
    return X[i][2] if i >= 0 else None
@functools.cache
def anc(a, b): return run('merge-base', '--is-ancestor', a, b).returncode == 0
pool = list(lines(G + '/builder-pool.log'))
W = [e for e in pool if SINCE <= e['utc'] < UNTIL]
heads = {}
def head(tree):  # (time, old, new, words) of a tree's HEAD
    n = tree.split('/')[-1]
    if n not in heads:
        p = f'{G}/worktrees/{n}/logs/HEAD'; heads[n] = []
        for l in open(p) if os.path.exists(p) else ():
            m = re.match(r'(\w+) (\w+) .*> (\d+) \S+\t?(.*)', l)
            if m: heads[n].append((int(m[3]), m[1], m[2], m[4]))
    return heads[n]
def merge(tip, base, work):  # (the tree made, the files in conflict), None where git cannot say
    o = run('merge-tree', '--write-tree', '--name-only', '--no-messages', f'--merge-base={base}', tip, work)
    if o.returncode not in (0, 1): return None
    l = o.stdout.splitlines()
    return l[0], set(x for x in l[1:] if x) if o.returncode else set()
def commit(tree, parent): return git('-c', 'user.name=x', '-c', 'user.email=x', 'commit-tree', tree, '-p', parent, '-m', 'x')
def work_of(e):  # the commit the hand-in laid down, and the one it was built on
    t = ts(e['utc']); c = [h for h in head(e['tree']) if t - 90 <= h[0] <= t + 1 and h[1] != h[2] and not h[3].startswith(('checkout', 'reset'))]
    for h in reversed(c):
        if git('rev-parse', h[2] + '^') == h[1]: return h[2], h[1]
def judge(e, take):
    w = work_of(e)
    if not w: return 'cannot say: the log of the tree is gone'
    w, base = w; s0, s1 = at(S, ts(take['utc'])), at(S, ts(e['utc']))
    e['work'], e['base'], e['s0'], e['s1'] = w, base, s0, s1
    if s0 is None: return 'cannot say: staging at the start not known'
    if not anc(base, s0) : return 'met anyway: the tree already stood on a later staging'
    if not anc(base, at(D, ts(take['utc']))): return 'met anyway: the tree started at staging'
    hard = {p.split(' (')[0] for p in e.get('paths', []) if 'its rule would resolve it' not in p}
    now = merge(s1, base, w)
    if now is None: return 'cannot say: git'
    e['hard'] = sorted(hard & now[1])
    if not e['hard']: return 'cannot say: the conflict does not come again'
    # what reached staging after the start, laid on the tree's own base without what staging held then
    late = merge(base, s0, s1)
    if late is None: return 'cannot say: git'
    after = merge(commit(late[0], base), base, w)
    if after is None: return 'cannot say: git'
    moved = set(git('diff', '--name-only', s0, s1).splitlines())
    rest = {f for f in e['hard'] if f in moved and (f in after[1] or f in late[1])}
    e['rest'] = sorted(rest)
    if not rest: return 'spared'
    return 'met anyway: with work handed in after the start' if rest - late[1] else 'not told apart: both'
iso = lambda t: datetime.datetime.fromtimestamp(t, datetime.UTC).strftime('%Y-%m-%dT%H:%M:%SZ')
rows = []; last = {}; done = collections.defaultdict(list)
for e in pool:
    if e['event'] == 'done': done[e.get('tree'), e.get('detail')].append(e)
for e in pool:
    if e['event'] == 'take': last[e['tree']] = e
    if e['event'] == 'hand-in-conflict' and SINCE <= e['utc'] < UNTIL:
        t = last.get(e['tree']); r = dict(e)
        r['verdict'] = judge(r, t) if t and t['detail'] == e['detail'] else 'cannot say: no start'
        r['take'] = t and t['utc']
        nx = [d['utc'] for d in done[e.get('tree'), e.get('detail')] if d['utc'] >= e['utc']]
        r['to_done_min'] = round((ts(min(nx)) - ts(e['utc'])) / 60, 1) if nx else None
        rows.append(r)
# the trees handed out at develop, by what staging held then
lane = list(lines(LANE + '/lane.jsonl'))
ej = [(x['utc'], x['change'], x.get('revert')) for x in lane if x.get('event') == 'eject' and x.get('why') == 'red' and x['utc'] >= '2026-12-20']
snap = {}
for x in lane:
    if x.get('event') == 'run' and x.get('tier') == 'check' and 'prefix' not in x and x['utc'] >= SINCE: snap.setdefault(x['snapshot'], []).append((x['utc'], x['code']))
runs = sorted((v[0][0], k, max(c for _, c in v)) for k, v in snap.items())
stag = {(x['tree'], x['detail'], x['utc'][:15]) for x in pool if x['event'] == 'staging-start'}
starts = []
for e in W:
    if e['event'] != 'take': continue
    s0 = at(S, ts(e['utc']))
    if s0 is None: continue
    r = {'utc': e['utc'], 'task': e['detail'], 'tree': e['tree'], 's0': s0, 'dev': at(D, ts(e['utc'])), 'at_staging': (e.get('tree'), e.get('detail'), e['utc'][:15]) in stag}
    r['ejected'] = [c for u, c, v in ej if e['utc'] < u < iso(ts(e['utc']) + 86400) and anc(c, s0)]  # not yet taken out again at the start
    # the run that first judged this tip: the first whose snapshot holds it
    r['judged'] = next(((u, k, c) for u, k, c in runs if u > e['utc'] and anc(s0, k)), None)
    r['ahead'] = int(git('rev-list', '--count', f"{at(D, ts(e['utc']))}..{s0}") or 0)
    starts.append(r)
b = [x for x in starts if not x['at_staging'] and 'light' not in x['tree']]
sp = [r for r in rows if r['verdict'] == 'spared' and 'light' not in r['tree']]
print(f"builder's starts at develop: {len(b)}\nspared of a hundred of them: {100 * len(sp) / max(1, len(b)):.1f}")
print(f"a later ejected change under, of a hundred: {100 * sum(bool(x['ejected']) for x in b) / max(1, len(b)):.1f}")
if OUT: json.dump({'conflicts': rows, 'starts': starts}, open(OUT, 'w'), indent=0)
