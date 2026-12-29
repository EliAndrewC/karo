# The read-bar refusals of a window: how long, how much of it the file list, and how many calls were sent again unchanged.
# Usage: list.py <from> <until>, each a UTC time such as 2026-12-29T00:00
import glob, json, os, re, statistics as st, sys
A, B = sys.argv[1:3]
LEAD = "BLOCKED (builder-confine): a builder's call reads at most"
seen, again = {}, set()
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    calls, last = {}, None
    try: fh = open(f, errors='replace')
    except OSError: continue
    if os.path.getmtime(f) < __import__('datetime').datetime.fromisoformat(A + '+00:00').timestamp(): continue
    for l in fh:
        if '"tool_use"' not in l and LEAD not in l: continue
        try: d = json.loads(l)
        except ValueError: continue
        c = (d.get('message') or {}).get('content')
        for x in c if isinstance(c, list) else []:
            if not isinstance(x, dict): continue
            if x.get('type') == 'tool_use' and x['id'] not in calls:
                calls[x['id']] = json.dumps([x['name'], x['input'].get('command') or x['input']], sort_keys=True)
                if last and calls[x['id']] == calls.get(last): again.add(last)
                last = None
            if x.get('type') == 'tool_result' and x.get('is_error') and A <= d.get('timestamp', '') < B:
                t = x.get('content')
                s = t if isinstance(t, str) else ''.join(y.get('text', '') for y in t or [])
                i = s.find(LEAD)
                if 0 <= i <= 200: seen[x['tool_use_id']] = s[i:]; last = x['tool_use_id']
def rows(s): return re.findall(r'(?m)^  .*\n', s)
def files(s):
    m = re.search(r'(?m)^  and (\d+) more', s)
    return sum(' bytes, ' in r for r in rows(s)) + int(m[1] if m else 0)
def cut(s):  # the refusal as S2981 words it
    r = [re.sub(r'^  /\S*?/\.worktrees/[^/]+/', '  ', x) for x in rows(s) if ' bytes, ' in x]
    more = ['  and 9 more: `wc -c <files>`\n'] if files(s) > 2 else []
    return len(s) - sum(map(len, rows(s))) + sum(map(len, r[:2] + more))
def med(v): return st.median(v) if v else '-'
v = list(seen.values()); many = [s for s in v if files(s) > 1]
print(len(v), 'refusals: median characters', med([len(s) for s in v]), '| list', med([sum(map(len, rows(s))) for s in v]),
      '| the rest', med([len(s) - sum(map(len, rows(s))) for s in v]), '| as S2981 words them', med([cut(s) for s in v]))
print(len(many), 'of 2 files or more: median', med([len(s) for s in many]), '| as S2981 words them', med([cut(s) for s in many]))
print('list cut to two:', sum('more: `wc -c' in s for s in v), '| sent again unchanged:', len(again & set(seen)))
print('shorter as S2981 words them:', sum(cut(s) < len(s) for s in many), 'of', len(many), 'of 2 files or more')
