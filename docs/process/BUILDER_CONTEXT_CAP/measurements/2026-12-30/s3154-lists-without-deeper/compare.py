# The answers of the two halves of S3154's trial, read-only:  python3 -I compare.py <since> [<until>]
# A builder is a transcript of a b*/light* tree started in the window that asked LISTS=1. Its half is its task's number: even, the DEEPER WHEN
# lines left out since S3154 landed; odd, printed. A window from before the landing shows how far the halves differ by chance.
# `left out` counts the prints that say so: in a window after the landing it is every even builder and no odd one, else the window is wrong.
import collections, os, random, re, statistics as st, sys
HERE = os.path.dirname(os.path.abspath(__file__))
exec(open(HERE + '/../s3143-lists-print/lists.py').read().split('n = used = 0')[0])
HEAD = re.compile(r'((?:[A-Z]\d+\.)?[A-Z]\d+), its question lists alone')
PAGE = re.compile(r'docs/process/(question-lists/(?!answering|CLAUDE)[\w-]+|tooling-checklist)\.md')
half = collections.defaultdict(list)
for f in sorted(glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl') + glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl')):
    start, ev, _ = load(f)
    if not SINCE <= start < UNTIL:
        continue
    task, told, size, answers, page, refused, blocked, calls = None, 0, 0, {}, 0, 0, 0, {}
    for kind, _, i, x in ev:
        if kind == 'call':
            cmd = calls[i] = str(x.get('command') or '')
            wrote = [str(x.get(k) or '') for k in ('new_string', 'content')] + [cmd]
            if task:
                for a in re.findall(r'\*\*Answer\*\*:[ \t]*((?!<)[^\n]{10,})', '\n'.join(wrote)):
                    answers[a] = 1  # the same words written twice are one answer
                read = str(x.get('file_path') or '') if 'new_string' not in x else ''
                page += bool(PAGE.search(read) or (re.search(r'\b(cat|sed|grep|head|awk)\b', cmd) and '**Answer**' not in cmd and PAGE.search(cmd)))
            continue
        m = HEAD.search(x)
        if m and not task and 'plan-section' in calls.get(i, ''):
            task, told, size = m.group(1), 'DEEPER WHEN lines left out' in x, len(x)
        elif task and re.search(r'\bplan-section\b.*\bLISTS=[2-9]', calls.get(i, '')):
            size += len(x)  # a later part of a long print (S3152)
        elif task and re.search(r'\bmake\b.*\bdecide\b', calls.get(i, '')):
            refused += bool(re.search(r'Error \d', x))
        elif task and 'wait-reply' in calls.get(i, ''):
            blocked += bool(re.search(r'\bBLOCKED\b', x))
    if task:
        half['odd' if int(task[-1]) % 2 else 'even'].append((task, told, size, list(answers), page, refused, blocked))

def of(rows, k):
    return sum(bool(r[k]) for r in rows)

for h in ('odd', 'even'):
    rows = half[h]
    if not rows:
        print(h, 'no builder'); continue
    ans = [a for r in rows for a in r[3]]
    print(f'{h}: builders {len(rows)}, left out {of(rows, 1)}, middle print {st.median(r[2] for r in rows):.0f}, wrote answers {of(rows, 3)}')
    print(f'  answers {len(ans)}, middle length {st.median(map(len, ans)) if ans else 0:.0f}, "not settled"', sum('not settled' in a.lower() for a in ans),
          ', name a deeper look', sum(bool(re.search(r'\bDEEPER\b|\bdeeper\b|went further', a)) for a in ans))
    print(f'  builders that opened a list page after the print {of(rows, 4)}, had make decide refuse {of(rows, 5)}, a plan review BLOCKED {of(rows, 6)}')
if len(sys.argv) > 3:  # answers to read by eye, the half not said, its key at the end
    pick = random.Random(1).sample([(h, r[0], a) for h in half for r in half[h] for a in r[3]], int(sys.argv[3]))
    for n, (_, _, a) in enumerate(pick, 1):
        print(f'{n}. {a[:600]}')
    print('key', [(n, h, t) for n, (h, t, _) in enumerate(pick, 1)])
