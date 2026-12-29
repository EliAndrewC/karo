# Would the change each of narrow.py's tasks handed in have met a conflict on develop's tip of its start, and not on staging's (S2226)? That
# is the need a shared file only hints at. python3 clash.py <.git with the reflogs> <.git of the hand-ins> <rows.json.narrow>   Reads only.
import sys, re, json, subprocess, datetime, bisect, collections
G0, GD, ROWS = sys.argv[1:4]
run = lambda *a: subprocess.run(['git', '-C', GD, *a], capture_output=True)
git = lambda g, *a: subprocess.run(['git', '-C', g, *a], capture_output=True).stdout.decode(errors='replace')
tips = lambda b: sorted((int(re.search(r'\{(\d+)', l)[1]), l.split()[0]) for l in git(G0, 'reflog', 'show', '--format=%H %gd', '--date=unix', b).splitlines())
D, S = tips('develop'), tips('staging')
at = lambda X, t: X[bisect.bisect([x for x, _ in X], t) - 1][1]
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
done = collections.defaultdict(set)
for l in open(GD + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        d = json.loads(l)
        for w in re.split(r'[ ,]+', d['detail'])[1:]:
            if d.get('commit'): done[d['detail'].split()[0], w].add((d['commit'], d['utc']))
CODE = ('rust/', 'scripts/', 'tests/', 'Makefile', '.claude/', '.settings/')
WEAK = re.compile(r'(sides|by-hand|refs|builder-steps)\.json$|Cargo\.lock$|git_starts_standing\.txt$')
def clash(tip, c):
    o = run('merge-tree', '--write-tree', '--name-only', '--no-messages', f'--merge-base={c}^', tip, c)
    if o.returncode not in (0, 1): return None
    return {f for f in o.stdout.decode(errors='replace').splitlines()[1:] if f.startswith(CODE)} if o.returncode else set()
R = json.load(open(ROWS))
for r in R:
    t = ts(r['utc']); k = (r['task'].split()[0], re.split(r'[ ,]+', r['task'])[1])
    cs = sorted((u, c) for c, u in done[k] if ts(u) > t)[:1]
    if not cs: r['clash'] = 'not handed in'; continue
    d, s = clash(at(D, t), cs[0][1]), clash(at(S, t), cs[0][1])
    if d is None or s is None: r['clash'] = 'cannot say'; continue
    only = d - s
    r['clash'] = 'needed staging' if {f for f in only if not WEAK.search(f)} else 'a generated list alone' if only else 'not needed'
    r['clash_files'] = sorted(only)[:4]
C = lambda rs: (len(rs), round(sum(r['secs'] for r in rs) / 60, 1))
for w in ('needed staging', 'a generated list alone', 'not needed', 'not handed in', 'cannot say'):
    rs = [r for r in R if r['clash'] == w]
    print(w, *C(rs), '| of them sharing a code file', C([r for r in rs if r.get('need') == 'shares a code file']))
print('\n| case | needed staging | min | not needed | min | not handed in | min |')
for k in sorted({r['case'] for r in R}):
    q = lambda *w: C([r for r in R if r['case'] == k and r['clash'] in w])
    print('|', k, '|', ' | '.join(str(x) for a in (q('needed staging'), q('not needed', 'a generated list alone', 'cannot say'), q('not handed in')) for x in a), '|')
N = [r for r in R if r['case'] == 'names a task']
print('\nA line that names a task:\n| kept at staging where | starts kept | min | needed lost | min | needless dropped | min |')
for v in N[0]['v']:
    n = [r for r in N if not r['v'][v]]; a = [r for r in n if r['clash'] == 'needed staging']; b = [r for r in n if r['clash'] != 'needed staging']
    print('|', v, '|', ' | '.join(str(x) for q in ([r for r in N if r['v'][v]], a, b) for x in C(q)), '|')
json.dump(R, open(ROWS.replace('.narrow', '.clash'), 'w'))
