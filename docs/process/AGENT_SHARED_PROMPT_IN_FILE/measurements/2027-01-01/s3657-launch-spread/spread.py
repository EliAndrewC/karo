# Finds each kind of launch's median and worst share of its opening read from the prompt cache, and where two of a kind part:
# python3 -I spread.py <from UTC> <to UTC>
# The share is cache_read / (cache_read + cache_creation + input) of a start's first call. `warm` starts read something. What the warm ones
# read is the text they share, so its size in tokens is where they part: one size is one text, several are as many versions of it.
# The last column: two launches in a row, their first user messages alike for that many characters, then the words of one from there.
# What a judge of the reviewer notes found unanswered in RN-071 is answered by it.
# PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
import json, glob, os, sys, collections as C
lo, hi = sys.argv[1], sys.argv[2]
kinds = C.defaultdict(list)
for f in {os.path.basename(p): p for p in sorted(glob.glob('/home/agent/.claude/projects/-[dk]*/**/*.jsonl', recursive=True))}.values():
    kind = first = None; text = ''; m = f[:-6] + '.meta.json'
    if os.path.exists(m):
        try: kind = json.load(open(m)).get('agentType')
        except ValueError: pass
    for l in open(f, errors='ignore'):
        try: d = json.loads(l)
        except ValueError: continue
        t = d.get('timestamp')
        if t and first is None:
            first = t
            if not lo <= t < hi: break
        if kind is None: kind = (d.get('agentSetting') if d.get('type') == 'agent-setting' else None) or d.get('agentName')
        g = d.get('message') or {}
        if d.get('type') == 'user' and not text:
            c = g.get('content'); text = c if isinstance(c, str) else ''.join(x.get('text', '') for x in c if isinstance(x, dict))
        if d.get('type') == 'assistant' and g.get('usage') and g.get('model') != '<synthetic>':
            u = g['usage']; r = u.get('cache_read_input_tokens', 0)
            whole = r + u.get('cache_creation_input_tokens', 0) + u.get('input_tokens', 0)
            kinds[(kind or 'session') + (', subagent' if '/subagents/' in f else ', headless'), g['model']].append((first, r, r / max(1, whole), text))
            break
for k, v in sorted(kinds.items(), key=lambda x: -len(x[1])):
    if len(v) < 4: continue
    v.sort(); s = sorted(x[2] for x in v); warm = sorted(x[2] for x in v if x[1]); sizes = C.Counter(x[1] for x in v if x[1]).most_common(4)
    parts = sorted((len(os.path.commonprefix([a[3], b[3]])), b[3]) for a, b in zip(v, v[1:]) if a[3] != b[3])
    at = parts[len(parts) // 2] if parts else (0, '')
    print('%s %s: %d starts, median %.0f%%, worst %.0f%%; %d warm, their median %.0f%%, worst %.0f%%; warm reads %s; messages part at %d: %r' % (*k, len(v), 100 * s[len(s) // 2], 100 * s[0], len(warm), 100 * warm[len(warm) // 2] if warm else 0, 100 * warm[0] if warm else 0, sizes, at[0], at[1][at[0]:at[0] + 30]))
