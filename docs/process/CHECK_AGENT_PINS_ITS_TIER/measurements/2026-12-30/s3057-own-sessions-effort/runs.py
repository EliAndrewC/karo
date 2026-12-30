# S2783: the effort each run of an agent really had, by the `effort` of its transcript's lines, beside the effort its row says.
# usage: runs.py <agent-models.json's agents, or all> [<to utc>], from the root of a tree. Three tables: runs begun since the row last moved, by how they
# were started; price in k, middle and mean, by model and effort since 2026-12-28T17:52Z; for two efforts on Sonnet, the ratio of the mean prices with its 95% range.
import collections, glob, json, os, random, re, statistics as st, subprocess, sys, datetime as dt
sys.path.insert(0, 'docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6')
from price import of
want, to = sys.argv[1].split(','), (sys.argv + ['9'])[2]
git = lambda *a: subprocess.run(['git', *a], capture_output=True, text=True).stdout
rows, since = {}, {}
for l in git('log', '--reverse', '--format=%H %ct', '--', '.settings/agent-models.json').splitlines():
    h, t = l.split()
    try: d = json.loads(git('show', h + ':.settings/agent-models.json'))
    except ValueError: continue
    for a, r in d.items():
        if r.get('effort') != rows.get(a): rows[a] = r.get('effort'); since[a] = dt.datetime.fromtimestamp(int(t), dt.UTC).isoformat()[:19]
seen, began, price = set(), collections.Counter(), collections.defaultdict(list)
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    if os.path.basename(f) in seen: continue      # the move to /karo left two copies of a transcript
    try: x = open(f, errors='replace').read(3000)
    except OSError: continue
    m, who = re.search(r'"agentSetting":"([\w-]+)"', x), None
    if m: who = m[1]
    meta = f[:-6] + '.meta.json'
    if os.path.exists(meta): who = json.load(open(meta)).get('agentType') or who
    at = re.search(r'"timestamp":"([^"]+)"', x)
    if who not in rows or not at or not (want == ['all'] or who in want) or at[1] >= to: continue
    if at[1] < min(since[who], '2026-12-28T17:52'): continue
    said = [json.loads(l) for l in open(f, errors='replace') if l.startswith('{') and '"type":"assistant"' in l]
    said = [r for r in said if r.get('type') == 'assistant']
    e = {r['effort'] for r in said if r.get('effort')}
    if not e: continue
    seen.add(os.path.basename(f)); e = '+'.join(sorted(e)); how = 'Agent tool' if '/subagents/' in f else 'own session'
    if at[1] >= since[who]: began[(who, rows[who], how, e)] += 1
    if at[1] >= '2026-12-28T17:52' and want != ['all']:
        price[(who, 'sonnet' if any('sonnet' in r['message'].get('model', '') for r in said) else 'opus', how, e)].append(of(f))
for k in sorted(began): print(k[0], 'row', k[1], '|', k[2], 'ran at', k[3], began[k])
print('of runs in sessions of their own:', sum(n for k, n in began.items() if k[2] == 'own session' and k[1] == k[3]), 'at the row\'s effort,',
      sum(n for k, n in began.items() if k[2] == 'own session' and k[1] != k[3]), 'not')
for k in sorted(price): print(*k, len(price[k]), 'runs, price middle', round(st.median(price[k])), 'mean', round(st.mean(price[k])))
r = random.Random('S2783')
for k in sorted(price):
    if k[1] == 'sonnet' and k[3] == 'low':
        for e in ('medium', 'high'):
            o = price.get(k[:3] + (e,), [])
            if len(o) > 4 < len(price[k]):
                q = sorted(st.mean(r.choices(price[k], k=len(price[k]))) / st.mean(r.choices(o, k=len(o))) for _ in range(4000))
                print(k[0], 'low over', e, round(st.mean(price[k]) / st.mean(o), 2), '95% range', round(q[100], 2), 'to', round(q[3900], 2))
