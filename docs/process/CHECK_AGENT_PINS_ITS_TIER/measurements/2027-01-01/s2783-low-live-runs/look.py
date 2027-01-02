# S2783's look: of the runs of the twelve agents it read, begun since <start>, how many ran at low and how many had a reply at another effort.
# usage: python3 -I look.py <start, ISO UTC>
import glob, json, os, re, sys
WHO = ('session-desk plan-review complaint-count rule-check spec-fidelity round-arbiter note-mark-check pace-look spec-amend analysis-read '
       'spec-cycle builder-step-check').split()
low, other, seen = 0, [], set()
start = sys.argv[1].rstrip('Z')
since = __import__('datetime').datetime.fromisoformat(start + '+00:00').timestamp()
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    try:
        if os.path.basename(f) in seen or 'builds-scratch' in f or os.path.getmtime(f) < since: continue
        head = open(f, errors='replace').read(3000)
    except OSError: continue
    m = re.search(r'"agentSetting":"([\w-]+)"', head); who = m[1] if m else None
    meta = f[:-6] + '.meta.json'
    if os.path.exists(meta): who = json.load(open(meta)).get('agentType') or who
    at = re.search(r'"timestamp":"([^"]+)"', head)
    if who not in WHO or not at or at[1] < start: continue
    got = set()
    for l in open(f, errors='replace'):
        if '"type":"assistant"' in l and l.endswith('}\n'):
            r = json.loads(l)
            if r.get('type') == 'assistant' and r.get('effort'): got.add(r['effort'])
    if not got: continue
    seen.add(os.path.basename(f))
    if got == {'low'}: low += 1
    else: other.append('%s %s %s' % (who, ','.join(sorted(got)), f))
print('runs at low', low)
print('runs at another effort', len(other))
print('\n'.join(other[:10]))
