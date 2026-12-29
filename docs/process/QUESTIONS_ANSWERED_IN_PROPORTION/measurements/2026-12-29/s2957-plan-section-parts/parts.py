# S2957: what `make plan-section` cost the builders begun in a window, by the part printed. Read-only.
# usage: python3 -I parts.py <SINCE iso> <UNTIL iso>
# Price as in S2536's things.py: tokens (characters / 3.3, a GUESS), written once at 2 and read again at .05 in each later call of the run.
import sys, os, json, glob, re, collections as C
a, b = sys.argv[1:3]
QUESTIONS = ('process questions', 'other lists', 'forms of an answer', 'names of lists not begun', 'form of the trigger', 'questions, no heading printed')
def part(l, cur):
    if l.startswith('### ') and ' Questions: ' in l: return QUESTIONS[0] if ' Questions: Process change' in l else QUESTIONS[1]
    if 'question lists not begun' in l: return QUESTIONS[3]
    if l.startswith('Each answer names'): return QUESTIONS[2]
    if l.startswith('The trigger to add'): return QUESTIONS[4]
    if 'WHAT WAS TRIED BEFORE' in l or l.startswith('Its card says'): return 'tried before'
    if l.startswith(('==> ', '### ')): return 'section'
    # a call cut by grep or sed prints a question without the heading of its list
    if cur == 'other' and re.match(r'(\d+: ?|\d+-)?(\d+\. \*\*|   - \*\*)', l): return QUESTIONS[5]
    return cur
def runs(f):
    ids, done, seen, rows, builder, t0 = {}, set(), set(), [], False, None
    try: h = open(f, errors='replace')
    except OSError: return None
    for i, l in enumerate(h):
        if t0 is None and (m := re.search(r'"timestamp":"([^"]+)"', l)):
            t0 = m[1]
            if not a <= t0 < b: return None
        builder |= i < 60 and 'BUILDER-BRIEF' in l
        if '"type":"assistant"' in l and (m := re.search(r'"id":"(msg_\w+)"', l)): seen.add(m[1])
        if 'plan-section' not in l and not any(x in l for x in ids): continue
        try: c = (json.loads(l).get('message') or {}).get('content')
        except (ValueError, AttributeError): continue
        for x in c if isinstance(c, list) else []:
            if x.get('type') == 'tool_use':
                m = re.search(r'make (?:-\S+ )*plan-section[^\n;|&]*', (x.get('input') or {}).get('command') or '')
                if m: ids[x['id']] = (m[0], len(seen))
            elif x.get('type') == 'tool_result' and x.get('tool_use_id') in ids and x['tool_use_id'] not in done:
                done.add(x['tool_use_id'])
                r = x.get('content')
                rows.append((*ids[x['tool_use_id']], r if isinstance(r, str) else ''.join(y.get('text', '') for y in r or [])))
    return (len(seen), rows) if builder and rows else None
R = [r for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True) if (r := runs(f))]
P, asked, begun, bare = C.Counter(), 0, 0, 0
for n, rows in R:
    asked += any('LISTS=1' in cmd for cmd, _, _ in rows)
    for cmd, at, text in rows:
        cur = 'other'
        for l in text.splitlines(True):
            cur = part(l, cur)
            P[cur] += len(l) / 3.3 * (2 + .05 * max(0, n - at - 1))
        if 'LISTS=1' not in cmd and ' Questions: Process change' in text:
            if re.search(r'\*\*Answer\*\*: (?!<one or two)', text): begun += 1
            else: bare += 1
k = len(R) * 1e3
print(f'{len(R)} builders that ran it, {sum(len(r) for _, r in R)} calls; k of price a run:')
for x, v in P.most_common(): print(f'{v / k:6.1f}  {x}')
print(f'question parts: {sum(P[q] for q in QUESTIONS) / k:.1f} of {sum(P.values()) / k:.1f}')
print(f'builders that asked LISTS=1: {asked}; plain calls that printed the process questions: {bare} with no answer begun, {begun} with one')
