# The tables of S3640 from the rows starts.py wrote.   python3 say.py <out.json> ...   Reads only.
import sys, json, collections, statistics as st
R, T = [], []
for p in sys.argv[1:]:
    d = json.load(open(p)); R += d['conflicts']; T += d['starts']
print(len(R), 'conflicts,', len({(r['tree'], r['detail'], r['take']) for r in R}), 'builders;', len(T), 'trees handed out')
# a later conflict of a builder whose first would have been spared is spared with it
first = {}
for r in sorted(R, key=lambda r: r['utc']):
    k = (r['tree'], r['detail'], r['take'])
    if k in first and first[k] == 'spared' and r['verdict'] != 'spared': r['verdict'] = 'spared: with its first'
    first.setdefault(k, r['verdict'])
by = collections.defaultdict(list)
for r in R: by[r['verdict']].append(r['to_done_min'])
for k, v in sorted(by.items(), key=lambda x: -len(x[1])):
    m = [x for x in v if x is not None]
    print(f'| {k} | {len(v)} | {st.median(m) if m else "-"} | {sum(m):.1f} | {max(m) if m else "-"} |')
days = collections.defaultdict(collections.Counter)
for r in R: days[r['utc'][:10]][r['verdict'].split(':')[0]] += 1
for d in sorted(days): print(d, dict(days[d]))
for w in (False, True):
    t = [x for x in T if x['at_staging'] == w]
    print('at staging' if w else 'at develop', len(t), '| tip held a change later ejected:', sum(bool(x['ejected']) for x in t),
          '| first run over the tip red:', sum(bool(x['judged'] and x['judged'][2]) for x in t), '| not judged:', sum(not x['judged'] for x in t),
          '| commits staging was ahead, middle:', st.median([x['ahead'] for x in t]) if t else '-')
# of the starts on a tip later ejected or red, those of one red run counted once
for w in (False, True):
    t = [x for x in T if x['at_staging'] == w]
    print('at staging' if w else 'at develop', 'changes ejected:', len({c for x in t for c in x['ejected']}), '| red runs:', len({x['judged'][1] for x in t if x['judged'] and x['judged'][2]}), '| judged:', sum(bool(x['judged']) for x in t))
