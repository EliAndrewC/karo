# PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start
# A look of the rule (S3664): how many builder's trees started at staging because the task's text names a crate, and how many minutes more
# than a start at develop their builds took that compiled a library. make look-script SCRIPT=<this file> ARGS=<since>   Reads only.
import collections, datetime, glob, json, os, statistics as st, subprocess, sys
SINCE = sys.argv[1]; WHY = sys.argv[2] if len(sys.argv) > 2 else 'text names the crate'  # '' for every start at staging
G = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def rows(f, word):
    for l in open(f, errors='replace'):
        if word not in l: continue
        try: yield json.loads(l)
        except ValueError: continue
pool = [e for e in rows(G + '/builder-pool.log', '"utc"') if e['utc'] >= SINCE]
done = collections.defaultdict(list); builds = collections.defaultdict(dict)
why = {(e['tree'], e['detail'], e['utc'][:15]): e.get('why', '') for e in pool if e['event'] == 'staging-start'}
for e in pool:
    if e['event'] == 'done': done[e.get('tree'), e.get('detail')].append(ts(e['utc']))
for f in glob.glob(G + '/karo-events/*.jsonl'):
    if os.path.getmtime(f) < ts(SINCE): continue
    for e in rows(f, '"step":"build"'):
        if e.get('t0', '') >= SINCE: builds[e.get('clone')][e['t0'], e.get('run')] = e
own = lambda b: any(q['kind'].startswith('lib-') and not q.get('served') for q in b.get('units', []))
took = {'case': [], 'develop': []}; n = 0
for e in pool:
    if e['event'] != 'take' or 'light' in e['tree']: continue
    w = why.get((e['tree'], e['detail'], e['utc'][:15])); case = w is not None and WHY in w
    n += case
    if w is not None and not case: continue  # at staging for another reason
    a = ts(e['utc']); end = min((t for t in done[e['tree'], e['detail']] if t > a), default=None)
    if end is None: continue
    took['case' if case else 'develop'].append(sum(ts(b['t1']) - ts(b['t0']) for b in builds[e['tree']].values() if a <= ts(b['t0']) <= end and own(b)) / 60)
more = st.mean(took['case']) - st.mean(took['develop']) if took['case'] and took['develop'] else 0
print(f"starts at staging for a crate named: {n}\nminutes compiled a start over develop's: {max(0, more):.2f}")
