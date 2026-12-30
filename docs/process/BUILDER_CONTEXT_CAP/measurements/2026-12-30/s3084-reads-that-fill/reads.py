# What the builders started since <ISO UTC> read, those past 290,000 tokens of context apart (S3084):
#   python3 -I reads.py 2026-12-29T18 [<until>]
# Only `user` and `assistant` rows are read: an `api-request-blob` row holds a second copy of a message, and counting it makes reads some 1.7 times too many.
import glob, json, os, re, sys
from collections import Counter

SINCE = sys.argv[1]
UNTIL = sys.argv[2] if len(sys.argv) > 2 else '9'
FN = re.compile(r'^\s*(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*fn (\w+)')
SHELL_READ = re.compile(r'\b(cat|sed -n|head|tail)\b')


def events(rows):
    """(kind, text, command) in order: `said` what the builder typed, `got` what a tool gave back."""
    calls = {}
    for r in rows:
        content = r['message'].get('content')
        for x in content if isinstance(content, list) else []:
            if x.get('type') == 'tool_use':
                calls[x['id']] = x['input'].get('command') or x['input'].get('file_path') or ''
                yield 'said', json.dumps(x['input']), ''
            elif x.get('type') == 'text':
                yield 'said', x['text'], ''
            elif x.get('type') == 'tool_result':
                t = x.get('content')
                t = t if isinstance(t, str) else ''.join(y.get('text', '') for y in t or [] if isinstance(y, dict))
                yield 'got', t, calls.get(x['tool_use_id'], '')


def functions(text):
    sizes, now = Counter(), None
    for line in text.split('\n'):
        m = FN.match(line)
        now = m.group(1) if m else now
        if now:
            sizes[now] += len(line) + 1
        if line == '}':
            now = None
    return sizes


def builder(ev):
    """Function text printed and the part in functions never named afterward; the same of files a refusal had named; refusals."""
    c, refused = Counter(), set()
    for i, (kind, text, cmd) in enumerate(ev):
        if kind != 'got':
            continue
        if "BLOCKED (builder-confine): a builder's call reads at most" in text[:300]:
            files = re.findall(r'^\s+(\S+\.rs): \d+ of', text, re.M)
            c['refusals'] += 1
            c['with Rust'] += bool(files)
            c['listing functions'] += 'Functions of ' in text
            refused |= {os.path.basename(f) for f in files}
            continue
        if '.rs' not in cmd or not (SHELL_READ.search(cmd) or cmd.endswith('.rs')):
            continue
        later = set(re.findall(r'\w+', ' '.join(t for k, t, _ in ev[i + 1:] if k == 'said')))
        for name, size in functions(text).items():
            for part in ['all'] + ['refused'] * any(f in cmd for f in refused):
                c[part] += size
                c[part + ' unused'] += size * (name not in later)
    return c


groups, seen = {True: [], False: []}, set()
for f in glob.glob(os.path.expanduser('~/.claude/projects/*worktrees-*/*.jsonl')):
    if os.path.basename(f) in seen:
        continue
    text = open(f, errors='replace').read()
    if '"agentSetting":"builder"' not in text[:3000]:
        continue
    rows, starts = [], []
    for line in text.split('\n'):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        starts += [r['timestamp']] if r.get('timestamp') else []
        rows += [r] if r.get('type') in ('assistant', 'user') else []
    if not starts or not SINCE <= starts[0] < UNTIL:
        continue
    seen.add(os.path.basename(f))
    used = [r['message']['usage'] for r in rows if r['type'] == 'assistant' and r['message'].get('usage')]
    if used:
        top = max(sum(u.get(k) or 0 for k in ('input_tokens', 'cache_read_input_tokens', 'cache_creation_input_tokens')) for u in used)
        groups[top > 290000].append(builder(list(events(rows))))
for name, group in (('past 290k', groups[True]), ('under it', groups[False]), ('all', groups[True] + groups[False])):
    t = sum(group, Counter())
    n, rust = max(len(group), 1), max(t['with Rust'], 1)
    print(f"{name}: {len(group)} builders; function text {t['all'] / n / 1000:.1f} k characters each, never named after {t['all unused'] / max(t['all'], 1):.0%}; "
          f"refusals {t['refusals']}, with a Rust file {t['with Rust']}, listing functions {t['listing functions']}; "
          f"never named after, of refused files: {t['refused unused'] / rust / 1000:.1f} k characters a refusal with a Rust file ({t['refused unused'] / max(t['refused'], 1):.0%})")
