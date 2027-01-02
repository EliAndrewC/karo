# Where a small change's wall time goes by call, from its builder's transcript: the model's own time before and after its first code edit, and
# each call's time by what it ran; overlapping calls count once. Usage: model.py <rows.json> [from UTC]
import collections, functools, glob, json, os, re, statistics, sys
from datetime import datetime
sec = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
since = sys.argv[2] if len(sys.argv) > 2 else ''
R = [r for r in json.load(open(sys.argv[1])) if r['code'] and 0 < r['n'] < 10 and r['m'] is not None and r['utc'] >= since]
TELL = ('builder-checks', 'rust-test', 'rust-recheck', 'builder-done', 'decide', 'wait-reply', 'task-add', 'guard-messages', 'hooks-test', 'plan-section')
def kind(name, i):
    c = i.get('command', '')
    made = re.findall(r'(?<![\w-])make (?:-\S+ )*([a-z][a-z-]+)', c)
    for k in TELL:
        if k in made: return ('checks: ' if k.startswith(('builder-checks', 'rust-')) else 'make ') + k
    if made: return 'other make'
    if 'tail --pid' in c or name in ('Monitor', 'TaskOutput') or re.search(r'sleep \d', c): return 'waiting on a run in the background'
    if name in ('Edit', 'Write'): return 'edits'
    return 'reading and other calls'
@functools.cache
def begun(p):
    for l in open(p, errors='replace'):
        m = re.search(r'"type":"(?:user|assistant)".*"timestamp":"([^"]+)"', l)
        if m: return sec(m[1])
    return 0
out, turns, long, found = [], [], [], 0
for r in R:
    t = r['tree'].split('/')[-1]; A, B = sec(r['take']), sec(r['utc'])
    ev = []
    for p in {os.path.realpath(x) for d in ('-diagram--worktrees-', '-karo--worktrees-') for x in glob.glob(f'/home/agent/.claude/projects/{d}{t}/*.jsonl')}:
        if os.path.getmtime(p) < A or not A - 30 <= begun(p) <= B: continue
        L = []
        for l in open(p, errors='replace'):
            if '"timestamp"' in l:
                try: d = json.loads(l)
                except ValueError: continue
                if d.get('type') in ('user', 'assistant') and d.get('message'): L.append(d)
        if L and A - 30 <= sec(L[0]['timestamp']) <= B: ev += L
    if not ev: continue
    found += 1
    ev.sort(key=lambda d: d['timestamp'])
    start, calls, text, spans, first, ids = {}, {}, {}, [], None, set()
    for d in ev:
        ts = sec(d['timestamp']); c = d['message']['content']
        if d['type'] == 'assistant': ids.add(d['message'].get('id'))
        for b in c if isinstance(c, list) else []:
            if b['type'] == 'tool_use':
                start[b['id']] = ts; calls[b['id']] = kind(b['name'], b['input']); i = json.dumps(b['input']); text[b['id']] = i
                if first is None and (b['name'] in ('Edit', 'Write') and re.search(r'\.(rs|sh|json|mk|toml)"', i) or b['name'] == 'Bash' and re.search(r'(sed -i|perl -0?p?i|write_text|\.write\()', i)): first = ts
            elif b['type'] == 'tool_result' and b['tool_use_id'] in start: spans.append((start[b['tool_use_id']], ts, calls[b['tool_use_id']]))
    b0 = sec(ev[0]['timestamp']); got = collections.Counter(); got['tree taken, to the first line'] = max(0, b0 - A)
    cuts = sorted({max(b0, A), B, *(x for s in spans for x in s[:2] if b0 <= x <= B), *([first] if first and first < B else [])})
    for a, b in zip(cuts, cuts[1:]):
        on = [s for s in spans if s[0] <= a and s[1] >= b]
        k = min(on, key=lambda s: s[1] - s[0])[2] if on else ('the model, before its first edit' if first is None or a < first else 'the model, after it')
        got[k] += b - a
    got['(all before the first edit)'] = (first or B) - b0
    for x, y, k in spans:
        if y - x > 60: long.append((y - x, r['task'], k, next((c for i, c in text.items() if start[i] == x), '')[:110]))
    out.append(got); turns.append(len(ids))
print(f"{len(R)} changes, {found} with a transcript; turns {statistics.median(turns)}; seconds a change")
allsum = sum(r['m'] for r in R) * 60
S = sum(sum(v for k, v in g.items() if k[0] != '(') for g in out)
print('| step | median | mean | share of all |\n|---|---:|---:|---:|')
for k in sorted({k for g in out for k in g}, key=lambda k: -sum(g[k] for g in out)):
    v = [g[k] for g in out]; print(f"| {k} | {statistics.median(v):.0f} | {sum(v) / len(v):.0f} | {100 * sum(v) / S:.0f}% |")
print(f'the whole by the steps {S / found:.0f} s a change, by the pool log {allsum / len(R):.0f}')

mid = sorted(range(len(out)), key=lambda j: sum(v for k, v in out[j].items() if k[0] != '('))
n = len(mid) // 4; half = [out[j] for j in mid[n:len(mid) - n]]
print('\nthe middle half of the changes by their whole time, mean seconds: ' + '; '.join(f"{k} {v:.0f}" for k, v in sorted(((k, sum(g[k] for g in half) / len(half)) for k in {k for g in half for k in g}), key=lambda x: -x[1]) if v >= 1))
print('\nthe longest calls:')
for x in sorted(long, key=lambda x: -x[0])[:25]: print(f"{x[0]:.0f} s | {x[1]} | {x[2]} | {x[3]}")
