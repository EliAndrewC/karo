# Whether a task's title tells that its builder will pass 290,000 tokens of context, by the Rust files and modules it names (S3084):
#   python3 -I wide.py <repository root> 2026-12-29T18 [<until>]
import glob, json, os, re, sys

ROOT, SINCE = sys.argv[1:3]
UNTIL = sys.argv[3] if len(sys.argv) > 3 else '9'
MODULE = re.compile(r'[\w/.-]+\.rs\b|\b[a-z_]\w*(?:::[a-z_]\w*)+|\brust/[\w/]+')
titles = {}
for f in glob.glob(ROOT + '/specs/*/standalone-tasks/S*.md'):
    m = re.search(r'^title: (.*)$', open(f, errors='replace').read(8000), re.M)
    if m:
        titles[os.path.basename(f)[:-3]] = m.group(1)
top, listed = {}, {}
for f in glob.glob(os.path.expanduser('~/.claude/projects/*worktrees-*/*.jsonl')):
    text = open(f, errors='replace').read()
    task = re.search(r'BUILDER-BRIEF standalone (S\d+) ', text)
    start = re.search(r'"timestamp":"([^"]+)"', text)
    if '"agentSetting":"builder"' not in text[:3000] or not task or not start or not SINCE <= start.group(1) < UNTIL:
        continue
    for line in text.split('\n'):
        if '"type":"assistant"' in line and line.startswith('{'):
            try:
                u = json.loads(line).get('message', {}).get('usage') or {}
            except ValueError:
                continue
            n = sum(u.get(k) or 0 for k in ('input_tokens', 'cache_read_input_tokens', 'cache_creation_input_tokens'))
            top[task.group(1)] = max(top.get(task.group(1), 0), n)
    listed[task.group(1)] = listed.get(task.group(1), False) or bool(re.search(r"reads at most \d+ bytes of files in all[^\"]{0,400}?\.rs: \d+ of", text))
rows = [(len(set(MODULE.findall(titles[t]))), n > 290000, len(titles[t]), listed[t]) for t, n in top.items() if t in titles]
for name, at, least in (('modules', 0, (2, 3, 4, 5)), ('letters of title', 2, (400, 600, 800))):
    for n in least:
        told = [r for r in rows if r[at] >= n]
        rest = [r for r in rows if r[at] < n]
        print(f'{name} >= {n}: {sum(r[1] for r in told)} of {len(told)} past 290k; under that {sum(r[1] for r in rest)} of {len(rest)}')
past = [r for r in rows if r[1]]
print(f'of {len(past)} tasks past 290k: a refusal naming a Rust file {sum(r[3] for r in past)}, four modules named {sum(r[0] >= 4 for r in past)}, either {sum(r[3] or r[0] >= 4 for r in past)}')
