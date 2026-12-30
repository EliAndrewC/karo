# What `make plan-section ... LISTS=1` put into builders' transcripts (S3143), read-only:
#   python3 -I lists.py 2026-12-29T22:19 [<until>]
# A builder is a transcript of a b*/light* tree started in the window; only `user`/`assistant` rows are read.
import collections, glob, json, re, statistics as st, sys
SINCE, UNTIL = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else '9'
Q = re.compile(r'^(\d+)\. \*\*(.*?)\*\*')

def text(x):
    return x if isinstance(x, str) else ''.join(y.get('text', '') for y in x or [] if isinstance(y, dict))

def parts(out):
    """characters of a print by part; and (list, number) -> characters of its two lines."""
    c, qs, key, part, lst = collections.Counter(), collections.defaultdict(collections.Counter), None, 'head', ''
    for line in out.split('\n'):
        s = line.strip()
        if line.startswith('### '):
            lst, key, part = re.sub(r'^### \S+ Questions: ([^,(]+).*', r'\1', line), None, 'head'
        elif Q.match(line):
            key, part = (lst, int(Q.match(line).group(1))), 'title'
        elif s.startswith('- **SETTLED BY**'):
            part = 'SETTLED BY'
        elif s.startswith('- **DEEPER WHEN**'):
            part = 'DEEPER WHEN'
        elif s.startswith('- **Answer**') or s.startswith('- **After the work**'):
            part = 'answer places'
        elif s.startswith('Each answer names'):
            part, key = 'head', None
        elif part in ('answer places',):
            part = 'title'
        c[part] += len(line) + 1
        if key:
            qs[key][part] += len(line) + 1
    return c, qs

def load(f):
    ev, turns, start = [], {}, ''
    for line in (open(f, errors='replace') if __import__('os').path.exists(f) else []):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        t, m = d.get('type'), d.get('message') or {}
        start = start or d.get('timestamp', '')
        if t == 'assistant':
            turns.setdefault(m.get('id'), len(turns))
            for b in m.get('content') or []:
                if b.get('type') == 'tool_use':
                    ev.append(('call', len(turns), b['id'], b.get('input') or {}))
        elif t == 'user' and isinstance(m.get('content'), list):
            for b in m['content']:
                if b.get('type') == 'tool_result':
                    ev.append(('res', len(turns), b['tool_use_id'], text(b.get('content'))))
    return start, ev, len(turns)

n = used = 0
all_result = carried_all = carried_lists = 0
calls, sizes, per, persisted, plain = 0, [], collections.Counter(), 0, []
total, byq = collections.Counter(), collections.defaultdict(collections.Counter)
kept, reread = [], []
outside = collections.Counter()
asked, deeper, answers, sessions = collections.Counter(), 0, 0, []
for f in glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl') + glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl'):
    start, ev, turns = load(f)
    if not SINCE <= start < UNTIL:
        continue
    n += 1
    cmds, mine = {}, 0
    for kind, turn, i, x in ev:
        if kind == 'call':
            cmds[i] = str(x.get('command', ''))
            for a in re.findall(r'\*\*Answer\*\*: ([^<\n]{10,})', str(x.get('new_string', '')) + str(x.get('command', '')) + str(x.get('content', ''))):
                answers += 1
                deeper += 'deeper' in a.lower()
            continue
        weight = len(x) * (turns - turn)
        carried_all += weight
        cmd = cmds.get(i, '')
        if not re.search(r'\bmake\b.*\bplan-section\b', cmd):
            continue
        at = x.find('question lists alone')
        if at < 0:
            plain.append(len(x))
            continue
        if '<persisted-output>' in x[:200] or 'Output too large' in x[:200]:
            path = re.search(r'saved to: (\S+)', x)
            kept.append((len(x), path and path.group(1)))
            later = [c for k, _, _, c in ev[ev.index((kind, turn, i, x)):] if k == 'call']
            name = path.group(1).rsplit('/', 1)[-1] if path else '?'
            reread.append(sum(name in json.dumps(c) for c in later))
        mine += 1
        calls += 1
        sizes.append(len(x))
        persisted_now = '<persisted-output>' in x[:200] or 'Output too large' in x[:200]
        carried_lists += weight
        persisted += '<persisted-output>' in x[:200] or 'Output too large' in x[:200]
        outside[persisted_now] += len(x) - len(x[at:].split('\n==>')[0])
        c, qs = parts(x[at:].split('\n==>')[0])
        total += c
        for k, v in qs.items():
            byq[k] += v
            asked[k] += 1
    per[mine] += 1
    if mine:
        sessions.append(f)

print('builders started in the window', n, ' with a LISTS=1 print', len(sessions), ' calls', calls, ' calls a builder', dict(sorted(per.items())))
print('LISTS=1 chars: total', sum(sizes), 'middle', st.median(sizes), 'largest', max(sizes), 'saved to a file by the harness', persisted)
print('saved outputs: chars put in context', sum(k for k, _ in kept), ' calls naming the saved file afterwards', sum(reread), 'in', sum(bool(r) for r in reread), 'builders')
print('share of characters carried (chars x turns after) of all tool results: %.2f%%' % (100 * carried_lists / carried_all))
print('plain plan-section: calls', len(plain), 'chars', sum(plain), 'middle', st.median(plain))
print('by part', {k: (v, round(100 * v / sum(total.values()), 1)) for k, v in total.most_common()})
print('answers written in calls', answers, 'of them saying deeper', deeper)
print('list | q | times printed | chars SETTLED BY | DEEPER WHEN | title')
for k in sorted(byq):
    v, m = byq[k], asked[k]
    print(k[0], k[1], m, v['SETTLED BY'] // m, v['DEEPER WHEN'] // m, v['title'] // m, sep=' | ')
full = []
for k, p in kept:
    try:
        full.append(len(open(p.rstrip('.')if not p.endswith('.txt') else p, errors='replace').read()))
    except (OSError, AttributeError):
        pass
print('saved outputs: whole chars of', len(full), 'of', len(kept), sorted(full))
print('characters of those results outside the print: in saved-file previews', outside[True], ' in the rest', outside[False])
