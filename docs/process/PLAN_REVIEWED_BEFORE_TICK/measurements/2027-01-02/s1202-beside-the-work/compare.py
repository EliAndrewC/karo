# Compares the first plan reviews sent before a builder's checks with those sent after them, from beside.py's rows and the review records.
# Usage: python3 -I compare.py <rows.json> <git common dir> [<how many late refusals with a harm to draw and print>]
import collections as C, glob, json, os, random, re, sys
from statistics import median
R = json.load(open(sys.argv[1])); records = C.defaultdict(list)
for p in glob.glob(sys.argv[2] + '/karo-plan-reviews/*.json'):
    num = os.path.basename(p)[:3]
    for row in json.load(open(p)).get('block_reviews', []):
        if row.get('declared') in ('make decide', 'round-arbiter'): continue
        for t in {m[1] for b in row['blocks'] if (m := re.match(r'### ([ST]\d+)\b', b))}: records[t if t[0] == 'S' else num + ' ' + t].append(row)
def harms(r):
    key = r['task'].replace('standalone ', '').split(',')[0]
    row = next((x for x in records[key] if x['reviewed'] == r['day'][:10] and x['verdict'] == r['verdict']), None)
    return None if row is None else [d for d in row['decisions'] if isinstance(d, dict) and d.get('ruling') == 'NOT LEGITIMATE' and str(d.get('harm') or '').strip()]
med = lambda x: f'{median(x):.0f}' if x else '-'
def line(name, G):
    b = [r for r in G if r['verdict'] == 'BLOCKED']; c = [r for r in G if r['verdict'] == 'CLEAR']
    if not G: return
    h = [harms(r) for r in G]; told = [x for x in h if x is not None]
    again = [r['rework'] for r in b if r['rounds'] > 1 and r['rework'] is not None]
    late = lambda v: med([r['to_done'] for r in v if r['to_done'] is not None])
    print(' | '.join(map(str, [name, len(G), f'{len(b)} ({100 * len(b) / len(G):.0f}%)', f'{sum(map(bool, told))} of {len(told)}', f'{med(again)} ({len(again)})', late(b), late(c),
        f"{sum(r['rounds'] for r in G) / len(G):.2f}", sum(r['rounds'] > 1 for r in c), med([r['edits'] for r in G]), med([r['edits_after'] for r in b]), med([r['took'] for r in G]), med([r['wait'] for r in G])])))
SONNET, RULED = '2026-12-28T19:42', '2026-12-23T16:00'
print('group | first reviews | BLOCKED | a harm named | s from a BLOCKED to the next round (n) | s BLOCKED to hand-in | s CLEAR to hand-in | rounds | sent again after a CLEAR | edits | edits after a BLOCKED | s a review took | s waited')
for name, a, b in (('before the ruling', '', RULED), ('ruled, the reviewer on Opus', RULED, SONNET), ('the reviewer on Sonnet', SONNET, '9')):
    G = [r for r in R if a <= r['day'] < b]; line(name, G)
    for w in ('before any edit', 'after an edit', 'after a check'): line('- sent ' + w, [r for r in G if r['when'] == w])
    line('- both of the first two', [r for r in G if r['when'] != 'after a check'])
random.seed(1202)
late = [r for r in R if r['verdict'] == 'BLOCKED' and r['day'] >= '2026-12-28T20:06' and r['when'] == 'after a check' and harms(r)]
for r in random.sample(late, int(sys.argv[3]) if len(sys.argv) > 3 else 0):
    print('\n' + r['task'], r['day'])
    for d in harms(r): print(' ', d['id'], '|', d.get('summary', ''), '| WHY', d.get('why', ''), '| HARM', d['harm'])
