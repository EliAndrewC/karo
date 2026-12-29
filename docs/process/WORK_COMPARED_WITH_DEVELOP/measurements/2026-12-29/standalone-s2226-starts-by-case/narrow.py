# Which narrower readings of a line that names a task would have kept the starts that needed `staging` and dropped the rest (S2226): each start
# of starts_by_why.py's rows, its line read as staging then held it, against the files of every hand-in it names.
# python3 narrow.py <.git with the reflogs> <.git of the hand-ins> <rows.json>   Reads only.
import sys, re, json, subprocess, datetime, bisect, collections
G0, GD, ROWS = sys.argv[1:4]
def git(g, *a): return subprocess.run(['git', '-C', g, *a], capture_output=True).stdout.decode(errors='replace')
def tips(b): return sorted((int(re.search(r'\{(\d+)', l)[1]), l.split()[0]) for l in git(G0, 'reflog', 'show', '--format=%H %gd', '--date=unix', b).splitlines())
D, S = tips('develop'), tips('staging')
at = lambda T, t: T[bisect.bisect([x for x, _ in T], t) - 1][1]
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
fc = {}
def files(c):
    if c not in fc: fc[c] = [f for f in git(GD, 'show', '-m', '--first-parent', '--format=', '--name-only', c).splitlines() if f]
    return fc[c]
def paths(line): return {p.strip('.').rstrip('/') for p in re.findall(r'[\w.-]+(?:/[\w.-]+)+/?', line)}
def crate(p):
    m = re.match(r'(rust/.*?)/(src|tests)(/|$)', p); return m[1] if m else None
def hit(ps, fs, by):
    if by == 'file': return any(f == p or f.startswith(p + '/') or f.endswith('/' + p) for p in ps for f in fs)
    return hit(ps, fs, 'file') or any(crate(f) and (crate(p) or p) == crate(f) for p in ps for f in fs)
CODE = ('rust/', 'scripts/', 'tests/', 'Makefile', '.claude/', '.settings/')
R = json.load(open(ROWS))
for r in R:
    t = ts(r['utc']); f, tk = r['task'].split()[0], re.split(r'[ ,]+', r['task'])[1]; st = at(S, t)
    if f == 'standalone': txt = git(GD, 'show', f'{st}:specs/open/standalone-tasks/{tk}.md').split('\n---')[0]
    else:
        p = [x for x in git(GD, 'ls-tree', '-r', '--name-only', st, 'specs/open/features').splitlines() if x.endswith(f'/F{f}.{tk}.md')]
        txt = git(GD, 'show', f'{st}:{p[0]}').split('\n---')[0] if p else ''
    r['head'] = txt; ps = {p for p in paths(txt) if not p.startswith('specs/')}
    names = {i for i in re.findall(r'\b[ST]\d+\b', txt) if i != tk}
    cs = {r['sha']} if 'sha' in r else set()
    log = git(GD, 'log', '--no-merges', '--format=%H%x09%s', f"{at(D, t)}..{st}").splitlines()
    for l in log:
        c, s = l.split('\t', 1); hd = s.split(': ')[0]
        if len(hd) < 60 and names & set(re.findall(r'\b[ST]\d+\b', hd)): cs.add(c)
    fs = [x for c in cs for x in files(c)]; w = (re.search(r'^waits-on: (.*)', txt, re.M) or ['', ''])[1]
    ahead = [x for x in git(GD, 'diff', '--name-only', f"{at(D, t)}...{st}").splitlines() if x.startswith(CODE)]
    r['found'] = bool(txt); r['ps'] = sorted(ps); code = any(x.startswith(CODE) for x in fs)
    waits = any(i in w for i in names if any(re.search(r'\b' + i + r'\b', x.split('\t', 1)[1].split(': ')[0]) for x in log))
    r['v'] = {'as now': True, 'code changed': code or waits, 'file named': hit(ps, fs, 'file') or waits, 'crate named': hit(ps, fs, 'crate') or waits,
              'a file ahead named': hit(ps, ahead, 'file') or waits, 'a crate ahead named': hit(ps, ahead, 'crate') or waits, 'waits-on alone': waits}
print('no line read:', sum(not r['found'] for r in R), 'no path on the line:', sum(not r['ps'] for r in R))
json.dump(R, open(ROWS + '.narrow', 'w'))
