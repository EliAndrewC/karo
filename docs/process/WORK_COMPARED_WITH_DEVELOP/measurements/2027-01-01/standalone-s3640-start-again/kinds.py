# The rows starts.py wrote, by the kind of tree, light (nothing compiles there) or builder's; and of the starts on a tip whose first run was
# red, how many of the tasks changed a crate that run was red in, so that their own checks would have met it (S3640).
# python3 kinds.py <the lane's folder> <.git>=<out.json> ...   Reads only.
import json, re, sys, collections, statistics as st, subprocess
def lines(p):
    for l in open(p, errors='replace'):
        try: yield json.loads(l)
        except ValueError: pass
reds, batch = collections.defaultdict(set), {}
for x in lines(sys.argv[1] + '/lane.jsonl'):
    if x.get('event') == 'snapshot': batch[x.get('id')] = x['snapshot']
    if x.get('event') == 'red-units': reds[x['snapshot']] |= {u.split(' ')[0] for u in x['units']}
    if x.get('event') == 'failed' and x.get('crate'): reds[x['snapshot']].add(x['crate'])
for r in lines(sys.argv[1] + '/repairs.jsonl'):
    if r.get('batch') in batch: reds[batch[r['batch']]] |= {u.split(' ')[0] for u in r.get('units') or []}
def crate(f):
    m = re.match(r'(rust/(?:gate/crates|gate/programs|guard/shared|guard|maps|\w+)/\w+)/', f)
    return m and m[1]
for a in sys.argv[2:]:
    G, p = a.split('='); d = json.load(open(p)); done = collections.defaultdict(list)
    for e in lines(G + '/builder-pool.log'):
        if e.get('event') == 'done' and e.get('commit'): done[e['tree'], e['detail']].append(e)
    kind = lambda t: 'light' if 'light' in t else 'builder'
    first, C = {}, collections.defaultdict(list)
    for r in sorted(d['conflicts'], key=lambda r: r['utc']):
        k = (r['tree'], r['detail'], r['take']); s = r['verdict'] == 'spared'
        C[kind(r['tree']), 'spared' if s else 'spared with its first' if first.get(k) else r['verdict'].split(':')[0]].append(r['to_done_min'])
        first.setdefault(k, s)
    print(p)
    for k, v in sorted(C.items()):
        m = [x for x in v if x is not None]; print('  ', *k, '|', len(v), '| minutes', round(sum(m)), '| middle', st.median(m) if m else '-', '| most', max(m, default='-'))
    for k in ('light', 'builder'):
        for w in (False, True):
            t = [x for x in d['starts'] if kind(x['tree']) == k and x['at_staging'] == w]
            red = [x for x in t if x['judged'] and x['judged'][2]]; named = own = 0
            for x in red:
                u = reds.get(x['judged'][1], set()); named += bool(u)
                n = [e for e in done[x['tree'], x['task']] if e['utc'] > x['utc']][:1]
                fs = subprocess.run(['git', '-C', G, 'show', '--format=', '--name-only', n[0]['commit']], capture_output=True, text=True).stdout.split() if n else []
                own += any(y == c or y.startswith(c + '/') for c in {crate(f) for f in fs} - {None} for y in u)
            print('  ', k, 'at staging' if w else 'at develop', len(t), '| first run red', len(red), '| what was red named', named, '| in a crate its task changed', own, '| held a change later ejected', sum(bool(x['ejected']) for x in t))
