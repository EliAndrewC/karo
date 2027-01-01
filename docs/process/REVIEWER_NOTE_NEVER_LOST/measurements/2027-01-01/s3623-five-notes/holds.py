# How often a Stop was held again in one turn of the coordinating session, and how often with the same words: python3 -I holds.py <transcript> <from UTC> <to UTC>
# A turn runs from one message that no Stop hold sent to the next. Each hold is a user record that opens "Stop hook feedback:".
import json, sys, collections as C
path, lo, hi = sys.argv[1:4]
turns, seen = [[]], set()
for line in open(path, errors='ignore'):
    if '"type":"user"' not in line: continue
    try: r = json.loads(line)
    except ValueError: continue
    if r.get('type') != 'user' or r.get('isSidechain') or not lo <= r.get('timestamp', '') < hi or r.get('uuid') in seen: continue
    seen.add(r.get('uuid'))
    c = (r.get('message') or {}).get('content')
    if isinstance(c, list):
        if any(p.get('type') == 'tool_result' for p in c): continue
        c = ''.join(p.get('text', '') for p in c)
    if not c: continue
    if c.startswith('Stop hook feedback:'): turns[-1].append(c)
    else: turns.append([])
held = [t for t in turns if t]
print('turns', len(turns), 'with a hold', len(held), 'holds', sum(map(len, held)))
print('turns by number of holds', dict(sorted(C.Counter(map(len, held)).items())))
print('turns where the very same words held twice', sum(len(set(t)) < len(t) for t in held))
if len(sys.argv) > 4:
    for t in held:
        if len(t) > 1: print('---'); [print('  *', h[20:20 + int(sys.argv[4])].replace('\n', ' ')) for h in t]
