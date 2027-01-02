# Writes one row for each fix builder's first plan review: what it had done before sending it, the verdict, and the time and edits after it.
# Usage: python3 -I beside.py <since iso> <until iso> <rows.json to write>; reads the harness's transcripts, about 5 minutes. compare.py reads the rows.
import collections as C, glob, json, os, re, sys
from datetime import datetime
since, until = sys.argv[1:3]
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
ROOT = os.path.expanduser('~/.claude/projects')
SKIP = re.compile(r'kept-builders|-ext-builds|-tmp|trial')
MAKE = r'(?:^|[\n;&|(]\s*)(?:\w+=\S+\s+)*(?:timeout\s+\S+\s+)?make\b[^|;&\n]*\b'
def bare(c): return re.sub(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b", '<<DOC', c, flags=re.S)
SRC = re.compile(r'(?:^|/)(?:rust|scripts|l7r|docs|\.claude|\.settings|research|map-data|Makefile)(?:/|$)')
def kind(name, i):
    c = str(i.get('command', ''))
    if name in ('Agent', 'Task'):
        p = str(i.get('prompt', ''))
        return 'review' if i.get('subagent_type') in ('spec-fidelity', 'plan-review', 'spec-fidelity-verify') and 'PLAN REVIEW' in p[:200] else 'agent'
    if name in ('Edit', 'Write', 'NotebookEdit'):
        p = str(i.get('file_path', '')).split('.worktrees/')[-1]
        if p.startswith('/tmp') or '-reports/' in p or 'scratch' in p: return 'scratch'
        return 'section' if 'specs/' in p else 'edit' if SRC.search(p) else 'scratch'
    if name != 'Bash': return 'read'
    b = bare(c)
    if re.search(MAKE + 'wait-reply', b): return 'wait'
    if re.search(MAKE + 'builder-done', b): return 'hand-in'
    if re.search(MAKE + '(?:builder-checks|rust-test|crate-checks|hooks-test|lint-fix)', b): return 'check'
    if re.search(r'sed -i|perl -\S*i|write_text|\.write\(|open\([^)]*[\'"]w|(?:cat|tee)\b[^\n]*>\s*(?!/tmp)|<<', c):
        if re.search(r'\b(?:rust|docs|scripts|\.claude|\.settings)/[\w/.-]+', c) and re.search(r'sed -i|perl -\S*i|write_text|\.write\(|open\([^)]*[\'"]w|>\s*(?:rust|docs|scripts|\.)', c): return 'edit'
        if 'specs/' in c: return 'section'
    return 'read'
def rows(f):
    with open(f, errors='replace') as h:
        for l in h:
            try: yield json.loads(l)
            except ValueError: pass
def words(c): return c if isinstance(c, str) else '\n'.join(x.get('text', '') for x in c or [] if isinstance(x, dict))
def verdict(f):
    # the reviewer's record line first, then the opening word of its last message
    said, end, rec = '', None, None
    for v in rows(f):
        end = v.get('timestamp') or end
        c = (v.get('message') or {}).get('content')
        for b in c if isinstance(c, list) else []:
            if b.get('type') == 'tool_result':
                m = re.findall(r'\b(BLOCKED|CLEAR)\b recorded for', words(b.get('content')))
                rec = m[-1] if m else rec
        if v.get('type') == 'assistant' and words(c).strip(): said = words(c)
    m = re.search(r'\b(BLOCKED|CLEAR)\b', said)
    return (rec or (m[1] if m else None)), (at(end) if end else None), said
out, seen = [], set()
lost = C.Counter()
for f in glob.glob(ROOT + '/**/*.jsonl', recursive=True):
    if SKIP.search(f[len(ROOT):]): continue
    try:
        if os.path.getmtime(f) < at(since): continue
        role, calls, res = None, [], {}
        for v in rows(f):
            c = (v.get('message') or {}).get('content')
            if role is None and v.get('type') == 'user':
                m = re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)', words(c)[:4000])
                role = m.groups() if m else False
            if role is False: break
            if 'timestamp' not in v: continue
            for b in c if isinstance(c, list) else []:
                if b.get('type') == 'tool_use' and b['id'] not in seen:
                    seen.add(b['id']); calls.append((b['id'], at(v['timestamp']), b['name'], b.get('input') or {}))
                elif b.get('type') == 'tool_result':
                    r = v.get('toolUseResult'); r = r if isinstance(r, dict) else {}
                    x = words(b.get('content'))
                    m = re.search(r'agentId: (\w+)', x)
                    res[b['tool_use_id']] = (at(v['timestamp']), r.get('agentId') or (m[1] if m else None))
    except FileNotFoundError: lost['gone while read'] += 1; continue
    if not role or role[2] != 'fix' or not calls: continue
    ks = [kind(n, i) for _, _, n, i in calls]
    if 'review' not in ks: continue
    n = ks.index('review')
    if not at(since) <= calls[n][1] < at(until): continue
    def judged(k):
        a = (res.get(calls[k][0]) or (0, None))[1]
        for d in (f[:-6] + '/subagents', os.path.dirname(f)):
            p = f'{d}/agent-{a}.jsonl'
            if a and os.path.exists(p): return verdict(p)
        return None, None, ''
    v, end, said = judged(n)
    if not v: lost['verdict not found'] += 1; continue
    # rounds: dispatches over two minutes after the last; two at once are one round
    rounds = [n]
    for k in range(n + 1, len(ks)):
        if ks[k] == 'review' and calls[k][1] - calls[rounds[-1]][1] > 120: rounds.append(k)
    done = next((k for k in range(n, len(ks)) if ks[k] == 'hand-in'), None)
    stop = rounds[1] if len(rounds) > 1 and (done is None or rounds[1] < done) else done
    t0 = calls[n][1]; span = lambda ks_, a, b: sum(1 for k in range(a, b) if ks[k] == ks_)
    late = [k for k in range(n, done if done is not None else len(ks)) if calls[k][1] >= end]
    wait = sum(res[calls[k][0]][0] - calls[k][1] for k in range(n, len(ks)) if ks[k] == 'wait' and calls[k][0] in res and calls[k][1] < (calls[done][1] if done is not None else 1e12))
    if calls[n][0] in res: wait += max(0, res[calls[n][0]][0] - t0 - 5)
    out.append(dict(task=role[0] + ' ' + role[1], t0=t0, day=datetime.utcfromtimestamp(t0).strftime('%Y-%m-%dT%H:%M'), verdict=v,
        before=span('edit', 0, n), when='after a check' if 'check' in ks[:n] else 'after an edit' if 'edit' in ks[:n] else 'before any edit',
        rounds=len(rounds), took=end - t0, rework=(calls[stop][1] - end) if stop is not None else None,
        to_done=(calls[done][1] - end) if done is not None else None, work=(calls[done][1] - calls[0][1]) if done is not None else None,
        edits_after=sum(1 for k in late if ks[k] == 'edit'), edits=ks.count('edit'), wait=wait, said=said[:3000], file=f))
json.dump(out, open(sys.argv[3], 'w'))
print(len(out), 'first reviews; left out:', dict(lost))
