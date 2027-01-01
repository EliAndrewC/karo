# What all builders' model calls read and wrote in the window, and each builder task's minutes and calls by where its tree started and by
# whether the first run of promotion's checks over the tip then standing was red (S3640).
# python3 totals.py <.git> <folder of transcripts> <out.json of starts.py> <since> <until>   Reads only.
import json, os, statistics as st, sys
G, P, F, SINCE, UNTIL = sys.argv[1:6]
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'tokens.py')).read().split("for w in ('spared'")[0]
sys.argv = ['tokens.py', P, F]; exec(src)
t = [0] * 5
for tree in {x['tree'] for x in d['starts']}:
    for c in calls(tree):
        if ts(SINCE) <= c[0] <= ts(UNTIL): t = [t[0] + 1] + [t[i] + c[i] for i in range(1, 5)]
print('all trees: calls, read from the cache, written to it, fresh, out:', *t)
done, g = {}, {}
for l in open(G + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        e = json.loads(l); done.setdefault((e['tree'], e['detail']), []).append(ts(e['utc']))
for x in d['starts']:
    a = ts(x['utc']); n = [t for t in done.get((x['tree'], x['task']), []) if t > a]
    if 'light' in x['tree'] or not n: continue
    c = [y for y in calls(x['tree']) if a <= y[0] <= n[0]]
    g.setdefault((x['at_staging'], bool(x['judged'] and x['judged'][2])), []).append(((n[0] - a) / 60, len(c), sum(y[1] for y in c) / 1e6))
for k, v in sorted(g.items()):
    print('at staging' if k[0] else 'at develop', 'red' if k[1] else 'green', len(v), '| middle minutes, calls, M read:', *(round(st.median(z), 1) for z in zip(*v)))
