# How many model calls the coordinating session makes a wake, and how large its context is at a call, a UTC day: python3 -I wakes.py <transcript> <from day>
# A wake is a user record of the main thread that carries no tool result: a message, a notice, a held Stop. A call is one answer of the model's.
import json, sys, collections as C
path, lo = sys.argv[1:3]
wakes, sizes, seen = C.Counter(), C.defaultdict(list), set()
for line in open(path, errors='ignore'):
    if '"type":"user"' not in line and '"type":"assistant"' not in line: continue
    try: r = json.loads(line)
    except ValueError: continue
    day, m = r.get('timestamp', '')[:10], r.get('message') or {}
    if r.get('isSidechain') or day < lo: continue
    if r['type'] == 'assistant':
        u = m.get('usage')
        if not u or m.get('id') in seen: continue
        seen.add(m['id'])
        sizes[day].append(sum(u.get(k, 0) for k in ('cache_read_input_tokens', 'cache_creation_input_tokens', 'input_tokens')))
    else:
        c = m.get('content')
        if isinstance(c, list) and any(p.get('type') == 'tool_result' for p in c): continue
        if c and not r.get('isMeta'): wakes[day] += 1
for day, s in sorted(sizes.items()):
    print(day, 'wakes', wakes[day], 'calls', len(s), 'a wake %.1f' % (len(s) / max(1, wakes[day])), 'mean context', sum(s) // len(s))
