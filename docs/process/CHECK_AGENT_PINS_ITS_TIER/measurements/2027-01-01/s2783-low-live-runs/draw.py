# S2783: draws <n> runs of each agent whose own replies all say effort low, by chance, and writes each to <dir>/<agent>-NN.txt: what it was
# asked, every step with what came back (cut), and its last message whole. Prints a line a run: agent, number, start, steps, file.
# usage: python3 -I draw.py <agents, by commas> <n> <dir> <to utc> [cut]. The first ten stay the same as <n> grows; <to utc> fixes the pool.
import glob, json, os, random, re, sys
want, n, out, to = sys.argv[1].split(','), int(sys.argv[2]), sys.argv[3], sys.argv[4]
cut = int(sys.argv[5]) if len(sys.argv) > 5 else 500
def text(c):
    if isinstance(c, str): return c
    return '\n'.join(x.get('text', '') if isinstance(x, dict) else str(x) for x in c or [])
def short(s, k): return s if len(s) <= k else s[:k * 2 // 3] + ' [... %d cut ...] ' % (len(s) - k) + s[-k // 3:]
pool, seen = {a: [] for a in want}, set()
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    if os.path.basename(f) in seen or 'builds-scratch' in f: continue      # two copies since the move to /karo; a trial's replay is no live run
    try: x = open(f, errors='replace').read(3000)
    except OSError: continue
    m = re.search(r'"agentSetting":"([\w-]+)"', x); who = m[1] if m else None
    meta = f[:-6] + '.meta.json'
    if os.path.exists(meta): who = json.load(open(meta)).get('agentType') or who
    at = re.search(r'"timestamp":"([^"]+)"', x)
    if who not in pool or not at or not '2026-12-28T17:52' <= at[1] < to: continue
    efforts = set()
    for l in open(f, errors='replace'):
        if '"type":"assistant"' in l and l.endswith('}\n'):
            r = json.loads(l)
            if r.get('type') == 'assistant' and r.get('effort'): efforts.add(r['effort'])
    if efforts != {'low'}: continue
    seen.add(os.path.basename(f)); pool[who].append((at[1], f))
os.makedirs(out, exist_ok=True)
for a in want:
    p = sorted(pool[a]); random.Random('S2783 ' + a).shuffle(p)
    print(a, len(p), 'runs at low')
    for i, (t, f) in enumerate(p[:n], 1):
        o, last, done, steps = [], '', set(), 0
        for l in open(f, errors='replace'):
            if not (l.startswith('{') and l.endswith('}\n')): continue
            r = json.loads(l)
            c = (r.get('message') or {}).get('content')
            if isinstance(c, str): c = [{'type': 'text', 'text': c}]
            for x in c or []:
                k = x.get('type'); one = (k, x.get('id') or x.get('tool_use_id') or x.get('text'))
                if one in done: continue
                done.add(one)
                if k == 'text' and r['type'] == 'assistant': o.append('SAYS: ' + short(x['text'], 250)); last = x['text']
                elif k == 'text' and re.match(r'\s*(<system-reminder>|# Environment)', x['text']): pass      # what every launch is told
                elif k == 'text': o.append('ASKED: ' + short(x['text'], 4000))
                elif k == 'tool_use': steps += 1; o.append('DOES: ' + short(json.dumps(x['input'], ensure_ascii=False), 700))
                elif k == 'tool_result': o.append('   GOT%s: ' % (' (error)' if x.get('is_error') else '') + short(text(x.get('content')), cut))
        g = '%s/%s-%02d.txt' % (out, a, i)
        open(g, 'w').write('\n'.join(o) + '\nLAST: ' + last + '\n')
        print(' %02d' % i, t[:16], steps, 'steps', os.path.getsize(g), f.replace(os.path.expanduser('~/.claude/projects/'), ''))
