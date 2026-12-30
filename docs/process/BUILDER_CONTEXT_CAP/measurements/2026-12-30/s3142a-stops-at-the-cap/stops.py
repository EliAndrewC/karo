# PROCESS: BUILDER_CONTEXT_CAP.cap
# S3142a: how many builders stop at the context cap, and whether a cut of what their reads print would have spared the builder after them.
# Read-only. usage: python3 -I stops.py <from, ISO UTC> <until, ISO UTC>
import sys, os, re, json, glob, collections as C, statistics as st
SINCE, UNTIL = sys.argv[1], sys.argv[2]
CAP, NEAR = 300000, 295000
WORD = re.compile(r'[A-Za-z0-9_./:]{4,}')
HEAD = re.compile(r'^(?:\S+?[:-])?(?:\d+[:\t-])?\s*(?:(?:pub(?:\([\w:]+\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:fn|struct|enum|trait|mod|macro_rules!)\s+\w+|impl\b.*|#{1,4} .+)')
def words(s):
    for w in WORD.findall(s):
        w = w.strip('./:')
        if len(w) >= 4 and (re.search(r'[_./:0-9]', w) or len(w) >= 11): yield w
WRITES = re.compile(r"sed -i|write_text|open\([^)]*['\"][wa]['\"]|git apply|(?<![0-9&>])>{1,2}\s*(?!/tmp|/ext|/dev)[\w./~$-]+\.\w+")
# the last message of a builder that left its task unfinished; every builder past the cap was also read by eye against it
OPEN = re.compile(r'(?i)\bnot met\b|nothing (?:is |was )?(?:yet )?handed in|not handed in|stopped (?:at|before|on)|half built|at (?:my|this builder.s) context cap')
def kind(name, inp):
    if name in ('Read', 'Grep', 'Glob'): return 'read'
    if name in ('Edit', 'Write'): return 'edit'
    if name != 'Bash': return 'other'
    c = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", '', inp.get('command', ''), flags=re.S)
    if re.search(r'(?:^|[;&|\n]|timeout \d+|=\S*)\s*make plan-section', c): return 'read'
    if re.search(r'(?:^|[;&|\n]|timeout \d+|=\S*)\s*make\b', c): return 'make'
    if WRITES.search(inp.get('command', '')): return 'edit'
    return 'read' if re.search(r'\b(cat|sed|head|tail|awk|nl|grep|rg|git|ls|find|wc)\b', c) else 'other'
def session(path):
    with open(path, errors='replace') as h:
        if 'BUILDER-BRIEF' not in h.read(60000): return None
        h.seek(0); rows, seen = [], set()
        for l in h:
            try: x = json.loads(l)
            except ValueError: continue
            if x.get('type') in ('user', 'assistant') and x.get('uuid') not in seen: seen.add(x.get('uuid')); rows.append(x)
    if not rows or not SINCE <= rows[0]['timestamp'] < UNTIL: return None
    first = json.dumps(rows[0]['message'].get('content'))
    m = re.search(r'BUILDER-BRIEF (\S+) (\S+)', first)
    if not m or 'KIND=' not in first[:400]: return None
    ctx, outp, spent, order, use, res, said, last, model, edit = {}, {}, {}, [], {}, [], [], '', '', None
    for x in rows:
        msg = x.get('message') or {}; c = msg.get('content'); i = msg.get('id')
        if x['type'] == 'assistant':
            if 'synthetic' in str(msg.get('model')): continue
            model = msg.get('model') or model; u = msg.get('usage') or {}
            if i not in ctx: order.append(i)
            ctx[i] = sum(u.get(k) or 0 for k in ('input_tokens', 'cache_read_input_tokens', 'cache_creation_input_tokens'))
            outp[i] = max(outp.get(i, 0), u.get('output_tokens') or 0)
            spent[i] = (u.get('input_tokens') or 0) + 1.25 * (u.get('cache_creation_input_tokens') or 0) + .1 * (u.get('cache_read_input_tokens') or 0) + 5 * outp[i]
        for b in c if isinstance(c, list) else []:
            t = b.get('type')
            if t == 'text' and x['type'] == 'assistant': last = b['text']; said.append((len(res), b['text']))
            elif t == 'tool_use':
                k = kind(b['name'], b['input']); use[b['id']] = (k, i)
                said.append((len(res), '\n'.join(str(v) for v in b['input'].values())))
                if k == 'edit' and edit is None: edit = i
            elif t == 'tool_result' and b.get('tool_use_id') in use:
                k = b.get('content'); k = k if isinstance(k, str) else '\n'.join(y.get('text', '') for y in k or [] if isinstance(y, dict))
                res.append((use[b['tool_use_id']], k))
    if not order: return None
    # tokens of a result: what the context grew by at the next call, less what the builder wrote, shared by the results' lengths
    tok = C.Counter(); by = C.defaultdict(list)
    for n, ((k, i), text) in enumerate(res): by[i].append(n)
    size = {}
    for a, b in zip(order, order[1:]):
        grew = max(0, ctx[b] - ctx[a] - outp[a]); tot = sum(len(res[n][1]) for n in by[a]) or 1
        for n in by[a]: size[n] = min(grew * len(res[n][1]) / tot, len(res[n][1]) / 1.5)
    # what of a read stood in no function, type or section with a line used later (S3142's rule): a bound from above on what was needless
    need = C.Counter(); later, texts, at = set(), [], len(said) - 1
    was = [set() for _ in res]; got = set()
    ks = sorted(said, key=lambda s: s[0]); j = 0
    for n, (_, text) in enumerate(res):
        while j < len(ks) and ks[j][0] <= n: got.update(words(ks[j][1])); j += 1
        was[n] = {w for w in words(text) if w not in got}; got.update(words(text))
    for n in range(len(res) - 1, -1, -1):
        while at >= 0 and ks[at][0] > n: later.update(words(ks[at][1])); texts.append(ks[at][1]); at -= 1
        (k, i), text = res[n]; tok[k] += size.get(n, 0)
        if k != 'read' or not text: continue
        whole, unused, blk = '\n'.join(texts), 0, []
        def shut(blk):
            for l in blk:
                s = re.sub(r'^(?:[\w./-]+[:-])?\d+[:\t-]\s*', '', l.strip())
                if any(w in later and w in was[n] for w in words(l)) or (len(s) >= 30 and s in whole): return 0
            return sum(len(l) + 1 for l in blk)
        for l in text.split('\n'):
            if HEAD.match(l): unused += shut(blk); blk = []
            blk.append(l)
        unused += shut(blk); need['unused'] += size.get(n, 0) * min(1, unused / (len(text) + 1))
    peak = max(ctx.values()); o = ctx[order[0]]; e = ctx[edit] if edit else peak
    return dict(f=path, task=(m[1], m[2]), t0=rows[0]['timestamp'], t1=rows[-1]['timestamp'], before=[len(order[:order.index(edit)]) if edit else len(order), sum(spent[i] for i in (order[:order.index(edit)] if edit else order))], peak=peak, open=o, edit=e, turns=len(order), tok=tok,
        unused=need['unused'], price=sum(spent.values()), wrote=sum(outp.values()), model=model, last=last, light='/light' in first[:400],
        repair='REPAIR' in first, open_left=bool(OPEN.search(last)))
runs = {}
for path in glob.glob(os.path.expanduser('~/.claude/projects/*--worktrees-*/*.jsonl')) + glob.glob(os.path.expanduser('~/.claude/projects/*/*/subagents/*.jsonl')):
    try:
        if os.path.getmtime(path) < __import__('calendar').timegm(__import__('time').strptime(SINCE[:16], '%Y-%m-%dT%H:%M')): continue
        r = session(path)
    except FileNotFoundError: continue
    if r: runs[os.path.basename(path)] = r
R = sorted(runs.values(), key=lambda r: r['t0']); tasks = C.defaultdict(list)
for r in R: tasks[r['task']].append(r)
past = [r for r in R if r['peak'] >= NEAR]
print(f'{len(R)} builders of {len(tasks)} tasks, {sum(r["price"] for r in R)/1e6:.1f} M price; tasks with 2 builders or more {sum(len(v) > 1 for v in tasks.values())}')
print(f'past {NEAR}: {len(past)} builders, task left open by {sum(r["open_left"] for r in past)}')
stop = lambda a, b: a['peak'] >= NEAR and a['open_left'] and not b['repair']
stops = []
for t, v in tasks.items():
    for a, b in zip(v, v[1:]):
        if stop(a, b): stops.append((t, a, b))
alone = [r for r in past if r['open_left'] and r is tasks[r['task']][-1]]
print(f'stopped at the cap with a next builder: {len(stops)}, of {len({s[0] for s in stops})} tasks; no next one, by the words of the last message: {len(alone)} {[r["task"][1] for r in alone]}')
other = [(t, a, b) for t, v in tasks.items() for a, b in zip(v, v[1:]) if not stop(a, b)]
print(f'next builders for another reason: {len(other)}, price {sum(b["price"] for *_, b in other)/1e6:.1f} M; after the cap {sum(b["price"] for *_, b in stops)/1e6:.1f} M')
print('of those: repairs of a red promotion', sum(b['repair'] for *_, b in other))
print('the next builders after a stop, before their first edit: turns %.1f of %.1f, price %.1f M' % (st.mean(b['before'][0] for *_, b in stops), st.mean(b['turns'] for *_, b in stops), sum(b['before'][1] for *_, b in stops) / 1e6))
for name, lo, hi in (('before S3084 landed', '', '2026-12-30T19:12'), ('since', '2026-12-30T19:12', '9')):
    n = sum(lo <= r['t0'] < hi for r in R); k = sum(lo <= a['t0'] < hi for _, a, _ in stops); print(f'{name}: {k} of {n} builders stopped, {100 * k / max(n, 1):.1f}%')
print('turns a task: one builder %.1f (%d), stopped at the cap %.1f (%d), other tasks of more builders %.1f' % (
    st.mean([v[0]['turns'] for v in tasks.values() if len(v) == 1]), sum(len(v) == 1 for v in tasks.values()),
    st.mean([sum(r['turns'] for r in tasks[t]) for t in {s[0] for s in stops}] or [0]), len({s[0] for s in stops}),
    st.mean([sum(r['turns'] for r in v) for t, v in tasks.items() if len(v) > 1 and t not in {s[0] for s in stops}] or [0])))
def fill(rs, name):
    n = len(rs); f = lambda g: sum(g(r) for r in rs) / n / 1e3
    print(f'{name} ({n}): peak {f(lambda r: r["peak"]):.0f} k = opening {f(lambda r: r["open"]):.0f}, reads {f(lambda r: r["tok"]["read"]):.0f}, make {f(lambda r: r["tok"]["make"]):.0f}, '
          f'edits\' answers {f(lambda r: r["tok"]["edit"]):.0f}, other {f(lambda r: r["tok"]["other"]):.0f}, own words {f(lambda r: r["wrote"]):.0f}; of reads in no used block {f(lambda r: r["unused"]):.0f}')
fill([s[1] for s in stops], 'builders stopped at the cap'); fill([r for r in R if r['peak'] < NEAR], 'the others')
print('\ntask | builders | peak k | turns | as one builder k: whole, less the next ones\' reading in | reads k | in no used block k | cut of reads needed, % | spared by it')
sp = C.Counter(); need = []
for t in dict.fromkeys(s[0] for s in stops):
    v = tasks[t]; k0 = next(i for i in range(len(v) - 1) if stop(v[i], v[i + 1])); w = [r for r in v[k0:] if not r['repair']]
    whole = w[0]['peak'] + sum(r['peak'] - r['open'] for r in w[1:]); lean = w[0]['peak'] + sum(r['peak'] - r['edit'] for r in w[1:])
    reads = sum(r['tok']['read'] for r in w); un = sum(r['unused'] for r in w); cut = 100 * (lean - CAP) / reads if reads else 999
    need.append(cut); S = {s: lean - s * un <= CAP for s in (.25, .5, 1)}
    for s in S: sp[s] += S[s]
    sp['whole'] += whole - un <= CAP; sp['any'] += lean <= CAP
    print(f'{t[0][:10]} {t[1]} | {len(v)} | {"+".join(str(r["peak"] // 1000) for r in w)} | {sum(r["turns"] for r in w)} | {whole // 1000}, {lean // 1000} | {reads / 1e3:.0f} | {un / 1e3:.0f} | {cut:.0f} | {[s for s in S if S[s]][:1]}')
if need: print(f'cut of all reads needed: middle {st.median(need):.0f}%; tasks spared, of {len(need)}, with the next ones\' reading in taken off: no cut {sp["any"]}, a quarter of the needless {sp[.25]}, half {sp[.5]}, all {sp[1]}; with it left in, all {sp["whole"]}')
