# Of the trial's even builders: the plan reviews BLOCKED that speak of a deeper look, and the builder whose print kept the lines; read-only:
#   python3 -I blocked.py <since> <until>      Also, for both halves: answers with no backquote, path, digit or "not settled" in them (names nothing).
import collections, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
B = HERE + '/../../2026-12-30/'
exec(open(B + 's3143-lists-print/lists.py').read().split('n = used = 0')[0])
HEAD = re.compile(r'((?:[A-Z]\d+\.)?[A-Z]\d+), its question lists alone')
bare, every = collections.Counter(), collections.Counter()
for f in sorted(glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl') + glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl')):
    if os.path.getmtime(f) < __import__('datetime').datetime.fromisoformat(SINCE + '+00:00').timestamp():
        continue
    start, ev, _ = load(f)
    if not SINCE <= start < UNTIL:
        continue
    task, calls, answers = None, {}, {}
    for kind, _, i, x in ev:
        if kind == 'call':
            cmd = calls[i] = str(x.get('command') or '')
            if task:
                for a in re.findall(r'\*\*Answer\*\*:[ \t]*((?!<)[^\n]{10,})', '\n'.join([str(x.get(k) or '') for k in ('new_string', 'content')] + [cmd])):
                    answers[a] = 1
            continue
        m = HEAD.search(x)
        if m and not task and 'plan-section' in calls.get(i, ''):
            task = m.group(1)
            if int(task[-1]) % 2 == 0 and 'DEEPER WHEN lines left out' not in x:
                print('KEPT', task, start, f[-45:], calls[i][:300], '|', x[:300].replace('\n', ' '))
        elif task and 'wait-reply' in calls.get(i, '') and re.search(r'\bBLOCKED\b', x):
            for s in re.findall(r'[^\n]*\b(?:DEEPER|[Dd]eeper)\b[^\n]*', x):
                print('BLOCKED', task, s[:900])
    if task:
        h = 'odd' if int(task[-1]) % 2 else 'even'
        every[h] += len(answers)
        bare[h] += sum(not re.search(r'[`/\d]|not settled', a) for a in answers)
for h in every:
    print(h, 'answers', every[h], 'name nothing', bare[h], f'{100 * bare[h] / every[h]:.1f}%')
