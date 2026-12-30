# S2782: draws <n> runs of session-desk of each effort by chance and writes each, its effort left out, to <dir>/case-NN.txt: asks,
# every step with what came back, report; dates read DAY. The key (case, effort, start, session, log) goes to <key>, opened once the verdicts stand.
# usage: python3 -I draw.py <n> <dir> <key> [cut], from the root of a tree. The first 10 of each effort stay the same as <n> grows.
import datetime as dt, glob, json, os, random, re, subprocess, sys
n, out, key = int(sys.argv[1]), sys.argv[2], sys.argv[3]; cut = int(sys.argv[4]) if len(sys.argv) > 4 else 700
W = {'medium': ('2026-12-28T17:52:23', '2026-12-29T05:50'), 'low': ('2026-12-29T06:32:33', '2026-12-30T04:05')}
G = subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True,check=True).stdout.strip()
sec = lambda s: dt.datetime.fromisoformat(s[:19]).timestamp()
desk = []
for l in open(G + '/karo-lane/watchdog.jsonl', errors='replace'):
    if '"event":"desk"' in l:
        d = json.loads(l); s = os.path.basename(d['log'])[len('session-desk-'):][:17]
        if s[:2] == '20': desk.append((dt.datetime.strptime(s, '%Y-%m-%dT%H%M%S').timestamp(), d))
pool = {'medium': [], 'low': []}
for f in glob.glob(os.path.expanduser('~/.claude/projects/-*--worktrees-coordinator/*.jsonl')):
    if '"agentSetting":"session-desk"' not in open(f, errors='replace').read(400): continue
    rows = [json.loads(l) for l in open(f, errors='replace') if l.startswith('{')]
    t = [r['timestamp'] for r in rows if r.get('timestamp')]
    if not t or not any(r.get('type') == 'assistant' and r['message'].get('model') != '<synthetic>' for r in rows): continue
    for e, (a, b) in W.items():
        if a <= t[0] < b: pool[e].append((t[0], f, rows))
picked = []
for e in pool:
    pool[e].sort(key=lambda r: r[0]); r = random.Random('S2782 ' + e); o = pool[e][:]; r.shuffle(o)
    print(e, len(o), 'runs')
    picked.append([(i, e) + x for i, x in enumerate(o[:n])])
os.makedirs(out, exist_ok=True); cases = []
for lo in range(0, n, 10):
    block = [x for p in picked for x in p[lo:lo + 10]]; random.Random('order %d' % lo).shuffle(block); cases += block
def text(c):
    if isinstance(c, str): return c
    return '\n'.join(x.get('text', '') if isinstance(x, dict) else str(x) for x in c or [])
def short(s, k): return s if len(s) <= k else s[:k * 2 // 3] + '\n   [... %d cut ...]\n' % (len(s) - k) + s[-k // 3:]
with open(key, 'w') as K:
    for no, (i, e, t0, f, rows) in enumerate(cases, 1):
        near = sorted((sec(t0) - s, j) for j, (s, d) in enumerate(desk) if 0 <= sec(t0) - s < 30)
        d = desk[near[0][1]][1] if near else {}
        K.write(json.dumps({'case': no, 'effort': e, 'start': t0, 'file': f, 'log': d.get('log'), 'woke': d.get('woke')}) + '\n')
        o = ['ASKS: %s' % json.dumps(d.get('asks'), ensure_ascii=False)]
        seen = set()
        for r in rows:
            c = (r.get('message') or {}).get('content')
            for x in c if isinstance(c, list) else []:
                k = x.get('type'); one = (k, x.get('id') or x.get('tool_use_id') or x.get('text'))
                if one in seen: continue
                seen.add(one)
                if k == 'text' and r['type'] == 'assistant': o.append('SAYS: ' + x['text'])
                elif k == 'tool_use': o.append('DOES: ' + x['name'] + ' ' + short(json.dumps(x['input'], ensure_ascii=False), 2500))
                elif k == 'tool_result': o.append('   GOT%s: ' % (' (error)' if x.get('is_error') else '') + short(text(x.get('content')), cut))
        o.append('REPORT: %s' % d.get('report'))
        open('%s/case-%02d.txt' % (out, no), 'w').write(re.sub(r'2026-12-(28|29|30)', 'DAY', '\n'.join(o)) + '\n')
