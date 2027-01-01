# What a builder's task compiled of libraries the shared cache did not serve, by where its tree started: seconds of processes, and seconds
# of the builds that compiled any, from the event log's build lines (S3640).
# python3 compiled.py <.git> <out.json of starts.py>   Reads only.
import collections, glob, json, statistics as st, sys, os, datetime
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
G, p = sys.argv[1:3]; d = json.load(open(p)); done = collections.defaultdict(list); B = collections.defaultdict(dict)
lo = min(x['utc'] for x in d['starts'])
for l in open(G + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        e = json.loads(l); done[e['tree'], e['detail']].append(ts(e['utc']))
for f in glob.glob(G + '/karo-events/*.jsonl'):
    if os.path.getmtime(f) < ts(lo): continue
    for l in open(f, errors='replace'):
        if '"step":"build"' not in l: continue
        try: e = json.loads(l)
        except ValueError: continue
        if e['t0'] >= lo: B[e['clone']][e['t0'], e.get('run')] = e
g = collections.defaultdict(list)
for x in d['starts']:
    if 'light' in x['tree']: continue
    a = ts(x['utc']); n = [t for t in done[x['tree'], x['task']] if t > a]
    if not n: continue
    cpu = wall = own = 0
    for e in B[x['tree']].values():
        if a <= ts(e['t0']) <= n[0]:
            u = [q for q in e.get('units', []) if q['kind'].startswith('lib-') and not q.get('served')]
            # a library compiled for its own file changed is the task's own work, as is none of the start's
            m = [q for q in u if not q.get('why', '').startswith('file ')]
            cpu += sum(q['secs'] for q in m); own += sum(q['secs'] for q in u)
            if u: wall += ts(e['t1']) - ts(e['t0'])
    g['staging' if x['at_staging'] else 'develop'].append((own / 60, cpu / 60, wall / 60))
for k, v in g.items():
    print(f'| {k} | {len(v)} |', ' | '.join(f'{st.median(c):.2f} | {st.mean(c):.2f}' for c in zip(*v)), '| compiled any', sum(c[0] > 0 for c in v))
import random  # the difference of the means, tasks drawn again 4,000 times with one seed
random.seed(3640); S, D = g['staging'], g['develop']
for i, w in enumerate(('all library seconds', 'not for their own file changed', 'minutes of builds that compiled one')):
    q = sorted(st.mean(random.choices([c[i] for c in S], k=len(S))) - st.mean(random.choices([c[i] for c in D], k=len(D))) for _ in range(4000))
    print(f'{w}: staging over develop {st.mean(c[i] for c in S) - st.mean(c[i] for c in D):.2f} min a start, 95% {q[100]:.2f} to {q[3900]:.2f}')
