# How many starts each way of reading "the task's text names a crate staging is ahead in" moves to staging, and how many spared conflicts
# it catches (S3664). python3 readings.py <.git> <out.json of S3640's starts.py>   Reads only.
import json, re, subprocess, sys
G, p = sys.argv[1:3]; d = json.load(open(p))
git = lambda *a: subprocess.run(['git', '-C', G, *a], capture_output=True, text=True, errors='replace').stdout
spared = {(r['tree'], r['detail'], r['take']) for r in d['conflicts'] if r['verdict'] == 'spared'}
names = {}
def text(s0, task):  # the task's own file as staging held it at the start, its questions left out
    f, *ids = re.split(r'[ ,]+', task); out = ''
    if s0 not in names: names[s0] = git('ls-tree', '-r', '--name-only', s0, 'specs/').splitlines()
    for i in ids:
        for n in names[s0]:
            if n.endswith(f'/standalone-tasks/{i}.md' if f == 'standalone' else f'/F{f}.{i}.md'):
                out += git('show', f'{s0}:{n}').split('Approach (checklist part A)')[0]; break
    return out
def own(t):  # title, description, touches and what follows the header, as named_crate.rs reads a task
    out = []
    for q in re.split(r'(?m)^(?=---\nid: )', t):
        m = re.match(r'---\n(.*?)\n---\n(.*)', q, re.S)
        if m: out += [l.split(': ', 1)[1] for l in m[1].splitlines() if l.startswith(('title: ', 'description: ', 'touches: '))] + [m[2]]
    return '\n'.join(out)
def folder(f):  # S3640's reading: `src` and `guide` count as crates
    m = re.match(r'rust/(?:gate/crates|gate/programs|guard/shared|guard|maps)/(\w+)/', f); return m and m[1]
def path(f):  # the folder over src, tests or the manifest, a workspace's own left out
    m = re.match(r'rust/(.+?)/(?:src/|tests/|Cargo\.toml$)', f); return m[1] if m and '/' in m[1] else None
last = lambda f: (path(f) or '').split('/')[-1] or None
word = lambda c, t: re.search(r'\b' + re.escape(c) + r'\b', t)
V = {"S3640's, every folder, the whole file": (2, folder, word, str),
     'a crate, the whole file': (2, last, word, str),
     'a crate, no header field name (built)': (3, last, word, own),
     "a crate's folder by its path": (2, path, word, str),
     'a crate, a one-word name only after / or a backquote': (2, last, lambda c, t: word(c, t) if '_' in c else re.search(r'[/`]' + c + r'\b', t), own)}
N = {k: [0, 0] for k in V}; ahead = {}; n = 0
for x in d['starts']:
    if x['at_staging'] or 'light' in x['tree']: continue
    n += 1; s = (x['tree'], x['task'], x['utc']) in spared; t = text(x['s0'], x['task']); k = x['dev'], x['s0']
    for v, (dots, c, q, of) in V.items():
        if (k, dots) not in ahead: ahead[k, dots] = git('diff', '--name-only', k[0] + '.' * dots + k[1]).splitlines()
        if any(q(y, of(t)) for y in {c(f) for f in ahead[k, dots]} - {None}): N[v][0] += 1; N[v][1] += s
print(n, "builder's starts at develop")
for v, (m, c) in N.items(): print('|', v, '|', m, '|', c, '|')
