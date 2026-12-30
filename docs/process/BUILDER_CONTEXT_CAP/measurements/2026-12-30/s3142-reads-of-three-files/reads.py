# PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred
# S3142: of the lines builders' calls printing 3 or more files put into context, what share is later used, and what an outline
# first, or a bar on files a call, would do. Read-only. usage: python3 -I reads.py <tree root> [files a call, default 3]
import sys, os, re, json, glob, collections as C
ROOT = sys.argv[1]; K = int(sys.argv[2]) if len(sys.argv) > 2 else 3
EXT = r'(?:rs|md|json|mk|sh|toml|txt|yaml|yml|html|css|js|py|csv|log|jsonl)'
PATH = re.compile(r'[\w./~*{},-]*[\w*}]\.' + EXT + r'\b|(?:^|[\s/])Makefile\b')
WORD = re.compile(r'[A-Za-z0-9_./:]{4,}')
def words(s):
    for w in WORD.findall(s):
        w = w.strip('./:')
        if len(w) >= 4 and (re.search(r'[_./:0-9]', w) or len(w) >= 11): yield w
HEAD = re.compile(r'^(?:\S+?[:-])?(?:\d+[:\t-])?\s*(?:(?:pub(?:\([\w:]+\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:fn|struct|enum|trait|mod|macro_rules!)\s+\w+|impl\b.*|#{1,4} .+)')
CACHE = {}
def content(p):
    if p not in CACHE:
        try: CACHE[p] = set(l.strip() for l in open(os.path.join(ROOT, p), errors='replace'))
        except OSError: CACHE[p] = set()
    return CACHE[p]
def rel(p): return re.sub(r'^.*?/\.worktrees/[^/]+/|^/karo/', '', p)
def named(cmd):
    files = []
    body = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", '', cmd, flags=re.S)
    if re.search(r"write_text|open\([^)]*['\"][wa]['\"]", cmd) or re.search(r"^\s*(cd [^;&\n]+[;&\n]+\s*)?python3?\b", cmd): return None
    if re.search(r"sed -i|(?<![0-9&>])>{1,2}\s*(?!/dev/null)[\w./~$-]+", re.sub(r"'[^']*'|\"[^\"]*\"", "''", body)): return None
    for seg in re.split(r'&&|\|\||;|\n|\|', body):
        m = re.match(r'\s*(?:for .*? do\s+|do\s+)?(cat|sed|head|tail|awk|nl|grep|rg)\b(.*)', seg)
        if m: files += [rel(p.strip()) for p in PATH.findall(m[2])]
    for m in re.finditer(r'\bfor \w+ in ([^;\n]+)[;\n]\s*do', body): files += [rel(p.strip()) for p in PATH.findall(m[1])]
    return list(dict.fromkeys(files))
def kind(files):
    c = C.Counter('rust' if f.endswith('.rs') else 'pages' if f.endswith('.md') else 'other' for f in files)
    return c.most_common(1)[0][0] if c else 'other'
def session(path):
    rows, seen = [], set()
    with open(path, errors='replace') as h:
        first = h.read(60000)
        if 'BUILDER-BRIEF' not in first: return None
        h.seek(0)
        for l in h:
            try: x = json.loads(l)
            except ValueError: continue
            if x.get('type') in ('user', 'assistant') and x.get('uuid') not in seen:
                seen.add(x.get('uuid')); rows.append(x)
    if not rows or not ('2026-12-29' <= rows[0].get('timestamp', '')[:10] <= '2026-12-30'): return None
    ev, use, model, msgs, done = [], {}, '', {}, False
    for x in rows:
        m = x.get('message') or {}; c = m.get('content')
        if x['type'] == 'assistant':
            model = m.get('model', model) if 'synthetic' not in str(m.get('model')) else model
            u = m.get('usage') or {}
            ctx = sum(u.get(k, 0) for k in ('input_tokens', 'cache_read_input_tokens', 'cache_creation_input_tokens'))
            old = msgs.get(m.get('id'), (0, 0, 0))
            msgs[m.get('id')] = (ctx, max(old[1], u.get('output_tokens', 0)), u)
        if isinstance(c, str): ev.append(('seen', c)); continue
        for b in c or []:
            t = b.get('type')
            if t in ('text', 'thinking'): ev.append(('said' if x['type'] == 'assistant' else 'seen', b.get(t, '')))
            elif t == 'tool_use':
                use[b['id']] = (b['name'], b['input'], m.get('id'))
                s = json.dumps(b['input']); ev.append(('said', '\n'.join(str(v) for v in b['input'].values())))
                if b['name'] == 'Bash' and re.search(r'make builder-done', b['input'].get('command', '')): done = True
                if b['name'] in ('Edit', 'Write'): ev.append(('edit', rel(b['input'].get('file_path', ''))))
                c_ = b['input'].get('command', '') if b['name'] == 'Bash' else ''
                if re.search(r"sed -i|write_text|open\([^)]*['\"][wa]['\"]|(?<![0-9&>])>{1,2}\s*(?!/tmp|/ext|/dev)[\w./~$-]+\.\w+", c_):
                    ev.extend(('edit', rel(p)) for p in PATH.findall(c_) if not p.strip().startswith(('/tmp', '/ext')))
            elif t == 'tool_result' and b.get('tool_use_id') in use:
                nm, i, mid = use[b['tool_use_id']]; k = b.get('content')
                out = k if isinstance(k, str) else '\n'.join(y.get('text', '') for y in k or [] if isinstance(y, dict))
                ev.append(('out', out, nm, i, mid, bool(b.get('is_error'))))
    if not done or 'opus' not in model: return None
    return ev, msgs
def price(u, out):
    return u.get('input_tokens', 0) + 1.25 * u.get('cache_creation_input_tokens', 0) + .1 * u.get('cache_read_input_tokens', 0) + 5 * out
T = C.Counter(); per = []
paths = glob.glob(os.path.expanduser('~/.claude/projects/*--worktrees-[bl]*/*.jsonl')) + glob.glob(os.path.expanduser('~/.claude/projects/*--worktrees-[bl]*/*/subagents/*.jsonl'))
for path in sorted(paths):
    if not re.search(r'--worktrees-(?:b|light)\d+/', path): continue
    try: s = session(path)
    except FileNotFoundError: continue
    if not s: continue
    ev, msgs = s; order = list(msgs); total = sum(price(v[2], v[1]) for v in msgs.values())
    T['price'] += total; T['builders'] += 1; T['turns'] += len(order)
    later_w, later_t, edited = [None] * len(ev), [], set()
    said = [i for i, e in enumerate(ev) if e[0] == 'said']
    later_text = {}; acc = []
    lw = set(); eds = set(); after = [None] * len(ev)
    for i in range(len(ev) - 1, -1, -1):
        e = ev[i]
        if e[0] == 'out': after[i] = (frozenset(lw), '\n'.join(reversed(acc)), frozenset(eds))
        elif e[0] == 'said': lw.update(words(e[1])); acc.append(e[1])
        elif e[0] == 'edit': eds.add(e[1].strip())
    seen = set(); n3 = 0
    for i, e in enumerate(ev):
        if e[0] in ('seen', 'said'): seen.update(words(e[1])); continue
        if e[0] != 'out': continue
        _, out, nm, inp, mid, err = e
        T['all_out_chars'] += len(out)
        cmd = inp.get('command', '') if nm == 'Bash' else ''
        files = named(cmd) if nm == 'Bash' else []
        if files is not None and nm == 'Bash' and not err:
            pref = set(m for m in re.findall(r'(?m)^([\w./-]+\.' + EXT + r')[:-]\d+[:-]', out))
            if re.search(r'\b(grep|rg)\b', cmd): files = list(dict.fromkeys(files + [rel(p) for p in pref]))
        if files is None or len(files) < K or err:
            seen.update(words(out)); continue
        how = 'search' if re.match(r'(?:\s*cd [^&;\n]+(?:&&|;|\n))?\s*(?:grep|rg)\b', cmd) else 'read'
        lw_, text, eds_ = after[i]
        lines = out.split('\n'); left = len(order) - order.index(mid) - 1 if mid in order else 0
        used, inedit = [], []
        for l in lines:
            st = l.strip()
            bare = re.sub(r'^(?:[\w./-]+[:-])?\d+[:\t-]\s*', '', st)
            u = any(w in lw_ and w not in seen for w in words(l)) or (len(bare) >= 30 and bare in text)
            used.append(u)
            f = l.split(':')[0]
            inedit.append(u or any((x == rel(f)) or (bare and len(bare) >= 12 and x in files and bare in content(x)) or (len(files) and x == rel(f)) for x in eds_))
        chars = [len(l) + 1 for l in lines]
        tot = sum(chars)
        # blocks an outline would name: from one function, type or heading line to the next
        blocks, outline = [[]], 0
        for j, l in enumerate(lines):
            if HEAD.match(l): blocks.append([]); outline += min(len(l.strip()), 70) + 7
            blocks[-1].append(j)
        kept = sum(chars[j] for b in blocks if any(used[j] for j in b) for j in b)
        any_used = kept > 0
        saved = (tot - kept - outline) / 3.3
        ctx = msgs.get(mid, (0, 0, {}))[0]
        gain = saved * (1.25 + .1 * left); turn = (.1 * ctx + 5 * 150) if any_used else 0
        for g in ('all', how, 'kind:' + kind(files)):
            T[g, 'calls'] += 1; T[g, 'chars'] += tot; T[g, 'lines'] += len(lines); T[g, 'files'] += len(files)
            T[g, 'used_lines'] += sum(used); T[g, 'used_chars'] += sum(c for c, u in zip(chars, used) if u)
            T[g, 'edit_lines'] += sum(inedit); T[g, 'block_chars'] += kept; T[g, 'outline'] += outline
            T[g, 'carried'] += tot * left; T[g, 'gain'] += gain; T[g, 'turncost'] += turn; T[g, 'extra_turns'] += any_used
            T[g, 'zero'] += not any_used
            if gain > turn: T[g, 'paying'] += 1; T[g, 'pay_net'] += gain - turn
        T['n%d' % min(len(files), 8)] += 1
        for k in (3, 4, 5, 6):
            if len(files) >= k: T['bar', k, 'calls'] += 1; T['bar', k, 'chars'] += tot; T['bar', k, 'used'] += sum(c for c, u in zip(chars, used) if u); T['bar', k, 'kept'] += kept; T['bar', k, 'ctx'] += ctx
        n3 += 1; seen.update(words(out))
    per.append((n3, len(order), total))
B = T['builders']
print('builders', B, 'turns a builder %.1f' % (T['turns'] / B), 'price M %.1f' % (T['price'] / 1e6))
med = lambda i: sorted(p[i] for p in per)[B // 2]
print('calls of %d+ files a builder: mean %.2f middle %d max %d; middle turns %d' % (K, sum(p[0] for p in per) / B, med(0), max(p[0] for p in per), med(1)))
print('files a call', {k: T[k] for k in sorted(k for k in T if isinstance(k, str) and re.match(r'n\d', k))})
for g in ('all', 'read', 'search', 'kind:rust', 'kind:pages', 'kind:other'):
    if not T[g, 'calls']: continue
    v = lambda k: T[g, k]
    print('%-11s calls %d chars %.2fM (%.1f%% of output) lines %d used %.1f%% of lines %.1f%% of chars; with edited files %.1f%% lines; used blocks %.1f%% chars; outline %.1f%% chars; calls no block used %d' % (
        g, v('calls'), v('chars') / 1e6, 100 * v('chars') / T['all_out_chars'], v('lines'), 100 * v('used_lines') / v('lines'), 100 * v('used_chars') / v('chars'), 100 * v('edit_lines') / v('lines'), 100 * v('block_chars') / v('chars'), 100 * v('outline') / v('chars'), v('zero')))
    print('            outline first: gain %.2fM turns cost %.2fM net %.2fM (%.1f%% of price), extra turns a builder %.1f; only where it pays (hindsight): %d calls net %.2fM' % (
        v('gain') / 1e6, v('turncost') / 1e6, (v('gain') - v('turncost')) / 1e6, 100 * (v('gain') - v('turncost')) / T['price'], v('extra_turns') / B, v('paying'), v('pay_net') / 1e6))
for k in (3, 4, 5, 6):
    c = T['bar', k, 'calls']
    print('bar at %d files: calls refused a builder %.2f, chars a refused call %d, used blocks %d, mean context %d; a refusal costs %.0fk units, the unused blocks of one call are worth about %.0fk' % (
        k, c / B, T['bar', k, 'chars'] / c, T['bar', k, 'kept'] / c, T['bar', k, 'ctx'] / c, (.1 * T['bar', k, 'ctx'] / c + 750) / 1e3, (T['bar', k, 'chars'] - T['bar', k, 'kept']) / c / 3.3 * 4 / 1e3))
