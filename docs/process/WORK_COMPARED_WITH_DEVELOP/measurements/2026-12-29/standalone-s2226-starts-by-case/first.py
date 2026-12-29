# The starts for a first name of the priority whose line develop lacked: how long until develop held it, whether staging then held code develop
# lacked, whether its line named held work, and whether the task changed a file of such code (S2226).
# python3 first.py <.git with the reflogs> <.git of the hand-ins> <rows.json>   Reads only.
import sys, re, json, subprocess, datetime, bisect, collections
G0, GD, ROWS = sys.argv[1:4]
git = lambda g, *a: subprocess.run(['git', '-C', g, *a], capture_output=True).stdout.decode(errors='replace')
tips = lambda b: sorted((int(re.search(r'\{(\d+)', l)[1]), l.split()[0]) for l in git(G0, 'reflog', 'show', '--format=%H %gd', '--date=unix', b).splitlines())
D, S = tips('develop'), tips('staging'); T = [t for t, _ in D]
at = lambda X, t: X[bisect.bisect([x for x, _ in X], t) - 1][1]
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
done = collections.defaultdict(set)
for l in open(GD + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        d = json.loads(l)
        for w in re.split(r'[ ,]+', d['detail'])[1:]:
            if d.get('commit'): done[w].add(d['commit'])
CODE = ('rust/', 'scripts/', 'tests/', 'Makefile', '.claude/', '.settings/')
tot = collections.Counter()
for r in json.load(open(ROWS)):
    if r['case'] != 'first of the priority': continue
    t = ts(r['utc']); f, i = r['task'].split()[0], re.split(r'[ ,]+', r['task'])[1]
    st, dv = at(S, t), at(D, t)
    has = lambda c: subprocess.run(['git', '-C', GD, 'cat-file', '-e', f'{c}:specs/open/standalone-tasks/{i}.md'], capture_output=True).returncode == 0
    held = next((x for x, c in D[bisect.bisect(T, t):] if has(c)), None) if f == 'standalone' else None
    code = {x for x in git(GD, 'diff', '--name-only', f'{dv}...{st}').splitlines() if x.startswith(CODE)}
    mine = {x for c in done[i] for x in git(GD, 'show', '--format=', '--name-only', c).splitlines()}
    line = git(GD, 'show', f'{st}:specs/open/standalone-tasks/{i}.md').split('\n---')[0]
    log = git(GD, 'log', '--no-merges', '--format=%s', f'{dv}..{st}').splitlines()
    named = {n for n in re.findall(r'\b[ST]\d+\b', line) if n != i and any(re.match(r'[^:]{0,50}\b' + n + r'\b[^:]*: ', s) for s in log)}
    need = 'names held work' if named else 'shares a file' if code & mine else 'not handed in' if not mine else 'none seen'
    tot[need] += 1; tot[need + ' s'] += r['secs']
    print(r['utc'][5:16], r['task'], round(r['secs'] / 60, 1), 'min; develop held the line after', 'never' if held is None else round((held - t) / 60), 'min;', len(code), 'code files ahead;', need, sorted(named)[:2], [x.split('/')[-1] for x in sorted(code & mine)][:3])
print({k: v if k[-2:] != ' s' else round(v / 60, 1) for k, v in tot.items()})
