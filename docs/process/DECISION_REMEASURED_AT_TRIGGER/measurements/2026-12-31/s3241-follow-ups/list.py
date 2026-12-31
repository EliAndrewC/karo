# Lists the open follow-ups of looks with what settles each: its reading, its later looks, and what changed at its rule since.
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
import glob, json, os, re, collections, sys

def head(text):
    return dict(m.groups() for m in re.finditer(r'^(\w+): (.*)$', text.split('\n---\n')[0], re.M))

S = 'specs/%s/standalone-tasks/'
rows = collections.defaultdict(list)
for f in glob.glob('docs/process/*/measurements/looks.jsonl'):
    D = f.split('/')[2]
    for line in open(f):
        r = json.loads(line)
        for name, fig in (r.get('figures') or {}).items():
            rows[(r['task'], D + '.' + r['rule'].split('.')[-1], name)].append((r['utc'], r.get('look', 0), fig))
titles = {}
for f in glob.glob('specs/*/standalone-tasks/S*.md'):
    titles[os.path.basename(f)[:-3]] = head(open(f).read()).get('title', '')
heads = collections.defaultdict(list)
for f in glob.glob('docs/process/*/history.md') + glob.glob('docs/process/*/history/*.md'):
    for m in re.finditer(r'^## (.*)$', open(f).read(), re.M):
        d = re.search(r'\((\d{4}-\d\d-\d\d), ([^`]*)', m[1])
        if d:
            heads[f.split('/')[2]].append((d[1], m[1]))
T = []
for f in glob.glob(S % 'open' + 'S*.md'):
    t = open(f).read(); h = head(t)
    if h.get('verify', '').startswith('DONE'):
        continue
    w = h.get('watch', '')
    if not w.startswith('look ') and 'did not do all it was for' not in h.get('title', ''):
        continue
    p = w.split()
    body = re.search(r'^### S\d+ \(found.*?\n\n(.*?)\n\nA further attempt', t, re.S | re.M)
    T.append((p[2] if len(p) > 3 else '?', int(os.path.basename(f)[1:-3]), p, h, body[1] if body else t[:1500], t))
T.sort()
byrule = collections.Counter(x[0] for x in T)
last = None
for rule, n, p, h, body, t in T:
    if rule != last:
        last = rule
        print(f'\n######## {rule} ({byrule[rule]} open)')
        for d, s in sorted(heads[rule.split(".")[0]], reverse=True):
            if d >= '2026-12-28' and rule.split('.')[-1] in s:
                print('  since:', s[:230])
    task = p[1] if len(p) > 3 else '?'; fig = p[3] if len(p) > 3 else '?'
    print(f'\n== S{n} of {task} [{titles.get(task, "")[:110]}] `{fig}`\n{body[:int(sys.argv[1]) if len(sys.argv) > 1 else 1500]}')
    for u, k, g in sorted(rows[(task, rule, fig)], key=lambda x: x[:2]):
        if True:
            print(f'  look {k} {u}: {g.get("stands")} {g.get("value")} ongoing={g.get("ongoing", False)} {(g.get("mended") or "")} {str(g.get("how") or "")[:0]}{("cmd " + g["target"]) if "target" in g else ""}')
    extra = t.split('### S%d Questions' % n)[0].split('then what landed since.')
    if len(extra) > 1 and extra[-1].strip():
        print('  NOTE:', extra[-1].strip()[:900])
print('\nopen', len(T), 'changes', len({x[2][1] for x in T if len(x[2]) > 3}), 'rules', len(byrule))
