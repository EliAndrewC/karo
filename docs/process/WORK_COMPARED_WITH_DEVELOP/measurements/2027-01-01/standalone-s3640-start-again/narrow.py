# Could the starts whose conflict staging would have spared be told at the start, by what the task's own text names? For each reading: how
# many of the spared conflicts it catches, and how many builder's starts it would move to staging (S3640).
# python3 narrow.py <.git> <out.json of starts.py>   Reads only.
import json, re, subprocess, sys
G, p = sys.argv[1:3]; d = json.load(open(p))
git = lambda *a: subprocess.run(['git', '-C', G, *a], capture_output=True, text=True, errors='replace').stdout
spared = {(r['tree'], r['detail'], r['take']) for r in d['conflicts'] if r['verdict'] == 'spared'}
CODE = ('rust/', 'scripts/', 'tests/', 'Makefile', '.settings/')
names, texts, ahead = {}, {}, {}
def text(s0, task):  # the task's own file as staging held it at the start, its questions left out
    f, *ids = re.split(r'[ ,]+', task); out = ''
    if s0 not in names: names[s0] = git('ls-tree', '-r', '--name-only', s0, 'specs/').splitlines()
    for i in ids:
        for n in names[s0]:
            if n.endswith(f'/standalone-tasks/{i}.md' if f == 'standalone' else f'/F{f}.{i}.md'):
                out += git('show', f'{s0}:{n}').split('Approach (checklist part A)')[0]; break
    return out
def crate(f):
    m = re.match(r'rust/(?:gate/crates|gate/programs|guard/shared|guard|maps)/(\w+)/', f)
    return m and m[1]
R = {'all': lambda t, a: True, 'names a file staging is ahead in': lambda t, a: any(re.search(r'(?<![\w.-])' + re.escape(f.split('/')[-1]) + r'\b', t) and f in t for f in a),
     'names such a file, or its folder and name': lambda t, a: any('/'.join(f.split('/')[-2:]) in t for f in a),
     'names a crate staging is ahead in': lambda t, a: any(re.search(r'\b' + c + r'\b', t) for c in {crate(f) for f in a} - {None})}
N = {k: [0, 0] for k in R}; none = n = 0
for x in d['starts']:
    if x['at_staging'] or 'light' in x['tree']: continue
    s = (x['tree'], x['task'], x['utc']) in spared; t = text(x['s0'], x['task']); n += 1; none += not t
    k = (x['dev'], x['s0'])
    if k not in ahead: ahead[k] = [f for f in git('diff', '--name-only', *k).splitlines() if f.startswith(CODE) or f.startswith('docs/')]
    for r, q in R.items():
        if q(t, ahead[k]): N[r][0] += 1; N[r][1] += s
print(n, "builder's starts at develop,", none, 'with no text found')
for r, (m, c) in N.items(): print('|', r, '|', m, '|', c, '|')
