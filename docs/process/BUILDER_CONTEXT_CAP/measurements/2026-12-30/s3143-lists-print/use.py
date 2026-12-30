# Answers a builder wrote beside the two lines it was printed (S3143): the lines a DEEPER WHEN was taken, and a sample to read by eye.
#   python3 -I use.py <since> <until> [sample]
import glob, json, random, re, sys
exec(open(__file__.replace('use.py', 'lists.py')).read().split("n = used = 0")[0])
pairs, ans = [], []
for f in sorted(glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl') + glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl')):
    start, ev, _ = load(f)
    if not SINCE <= start < UNTIL:
        continue
    shown, mine = '', []
    for kind, _, _, x in ev:
        if kind == 'res' and 'question lists alone' in x:
            shown = x
        elif kind == 'call':
            for v in (x.get('new_string'), x.get('command'), x.get('content')):
                mine += re.findall(r'\*\*Answer\*\*:[ \t]*((?!<)[^\n]{10,})', str(v or ''))
    ans += mine
    if shown and mine:
        pairs.append((f, shown, mine))
low = sum(bool(re.search(r'\bDEEPER\b|\bdeeper\b|[Gg]oing further|went further', a)) for a in ans)
print('answers', len(ans), ' naming a deeper look', low, ' "not settled"', sum('not settled' in a.lower() for a in ans), ' builders with both', len(pairs))
if len(sys.argv) > 3:
    for f, shown, mine in random.Random(1).sample(pairs, int(sys.argv[3])):
        print('=====', f.split('projects/')[1], len(mine))
        for a in mine[:6]:
            print('  -', a[:420])
