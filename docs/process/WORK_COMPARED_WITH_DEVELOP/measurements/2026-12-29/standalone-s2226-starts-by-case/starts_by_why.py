# PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start
# What each case of WORK_COMPARED_WITH_DEVELOP.staging_start cost, by the pool log's own `staging-start` lines, and how many of the starts
# for a named task needed what it handed in (S2226). Runs S2215's by_start.py for the minutes, then joins them to the starts by tree and time.
# python3 starts_by_why.py <.git of the builds> <.git of the hand-ins> <since> <until> <out.json>   Reads only. The two are one repository;
# they differ here because it moved from /diagram to /karo on 2026-12-29 at about 18:51Z.
import os, sys
G0, GD, SINCE_, UNTIL_, OUT = sys.argv[1:6]
here = os.path.dirname(os.path.abspath(__file__))
B_ = os.path.join(here, '../../../../RUST_BUILD_SETTINGS/measurements/2026-12-27/standalone-s2215-fill-short/by_start.py')
sys.argv = [B_, G0, SINCE_, UNTIL_, OUT + '.split']
exec(compile(open(B_).read().replace('__file__', repr(B_)), B_, 'exec'))
events = [json.loads(l) for l in open(G0 + '/builder-pool.log', errors='replace') if '"event":"staging-start"' in l or '"event":"take"' in l]
takes = D(list)
for e in events:
    if e['event'] == 'take': takes[e['tree'].split('/')[-1]].append((ts(e['utc']), e['detail']))
g2 = lambda *a: subprocess.run(['git', '-C', GD, *a], capture_output=True).stdout.decode(errors='replace')
CODE = ('rust/', 'scripts/', 'tests/', 'Makefile', '.claude/', '.settings/')
fcache = {}
def files(c):
    if c not in fcache: fcache[c] = {f for f in g2('show', '-m', '--first-parent', '--format=', '--name-only', c).splitlines() if f}
    return fcache[c]
done2 = D(set)
for l in open(GD + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        d = json.loads(l)
        for w in re.split(r'[ ,]+', d['detail'])[1:]:
            if d.get('commit') and d.get('handed_in') is not False: done2[d['detail'].split()[0].split('-')[0], w].add(d['commit'])
def kind_of(w):
    return ('names a task' if 'whose done commit' in w and 'line names' in w else 'WAITS=' if 'WAITS=' in w else 'first of the priority' if 'among the first' in w
            else '[blocking]' if 'is [blocking]' in w else 'names a commit' if 'line names' in w else 'own earlier hand-in' if 'own earlier' in w else 'other')
rows = []
for e in events:
    if e['event'] != 'staging-start' or not SINCE_ <= e['utc'] < UNTIL_: continue
    tr = e['tree'].split('/')[-1]; t = ts(e['utc']); w = e['why']
    nxt = min((x for x, d in takes[tr] if x > t + 60 and d != e['detail']), default=9e18)
    b = [x for x in LOG if x[1] == tr and t - 5 <= ts(x[0]) < nxt]
    r = {'utc': e['utc'], 'tree': tr, 'task': e['detail'], 'case': kind_of(w), 'secs': round(sum(x[5] for x in b)), 'crates': len(b), 'why': w}
    if r['case'] == 'names a task':
        m = re.search(r"line names (\S+ \S+), whose done commit (\w+)", w); r['named'], r['sha'] = m[1], m[2]
        theirs = files(m[2]); f0, tk = e['detail'].split()[0].split('-')[0], re.split(r'[ ,]+', e['detail'])[1:]
        mine = set().union(*[files(c) for i in tk for c in done2[f0, i]]) if tk else set()
        code = {f for f in theirs if f.startswith(CODE)}
        r['theirs_code'] = len(code); r['mine'] = len(mine)
        r['shared_code'] = sorted(code & mine)[:4]; r['shared_other'] = sorted((theirs - code) & mine)[:4]
        r['need'] = 'not handed in' if not mine else 'named changed no code' if not code else 'shares a code file' if code & mine else 'shares none'
        for d in ('open', 'closed', 'archive'):
            txt = g2('show', f"staging:specs/{d}/standalone-tasks/{tk[0]}.md") if f0 == 'standalone' else ''
            if txt:
                h = txt.split('\n---')[0]; i = m[1].split()[1]
                r['at'] = [l.split(':')[0] + ' ' + l[max(0, x.start() - 60):x.end() + 40] for l in h.splitlines() for x in re.finditer(r'\b' + i + r'\b', l)][:3]
                r['waits_on'] = (re.search(r'^waits-on: (.*)', h, re.M) or ['', ''])[1]; r['touches'] = (re.search(r'^touches: (.*)', h, re.M) or ['', ''])[1]; break
    rows.append(r)
json.dump(rows, open(OUT, 'w'), indent=0)
print('\nCASES', len(rows), 'starts,', round(sum(r['secs'] for r in rows) / 60), 'min')
def table(key, rs):
    n, s, z = C(), C(), C()
    for r in rs: n[key(r)] += 1; s[key(r)] += r['secs']; z[key(r)] += r['secs'] > 0
    for k, v in s.most_common(): print(f'| {k} | {n[k]} | {z[k]} | {v / 60:.1f} |')
table(lambda r: r['case'], rows)
table(lambda r: r['need'], [r for r in rows if r['case'] == 'names a task'])
