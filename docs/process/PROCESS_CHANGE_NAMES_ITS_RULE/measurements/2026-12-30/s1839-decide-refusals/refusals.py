# S1839: the refusals of `make decide` by cause, how many each cause alone brought, and which of them this change ends.
# usage: python3 -I refusals.py <SINCE iso> [<UNTIL iso>]   (reads the pool builders' transcripts; a run is one command that held `make decide`)
import collections as C, glob, json, os, re, sys
from datetime import datetime as T
a = sys.argv[1]; b = sys.argv[2] if len(sys.argv) > 2 else '9'
CAUSES = (('a review finding that names no harm', r'findings name no harm'),
          ('history entries not named', r'leaves out \d+ of the history'),
          ('a question on a process change open', r'questions on a process change (are not|for)'),
          ('no process rule named', r'names no process rule'),
          ('the form of the field `rule`', r"'s field `rule`: "),
          ('the form of a deferral', r'defers a defect without its form'),
          ('a figure or count with no label', r'carries no label'),
          ('an answer that names nothing to look up', r'nothing that can be looked up'),
          ('part A open', r"leaves part A|has no `### "),
          ('words given as the GM\'s', r'quotes the GM'))
runs, refused, who, every, alone, ended = 0, 0, set(), C.Counter(), C.Counter(), C.Counter()
since = T.fromisoformat(a.replace('Z', '+00:00')).timestamp()
for p in glob.glob(os.path.expanduser('~/.claude/projects/-*worktrees-*/*.jsonl')):
    if os.path.getmtime(p) < since: continue
    asked, task = {}, None
    for l in open(p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if not a <= (d.get('timestamp') or '') < b: continue
        c = (d.get('message') or {}).get('content') or []
        for x in [{'type': 'text', 'text': c}] if isinstance(c, str) else c:
            if x.get('type') == 'text' and not task:
                m = re.match(r'BUILDER-BRIEF (?:standalone )?(.{2,14}?) KIND', x['text']); task = m and m[1]
            if x.get('type') == 'tool_use': asked[x['id']] = str(x['input'].get('command', ''))
            if x.get('type') != 'tool_result' or not task or 'make decide' not in asked.get(x['tool_use_id'], ''): continue
            s = x.get('content'); s = s if isinstance(s, str) else ''.join(y.get('text', '') for y in s or [])
            runs += 1
            if not re.search(r'(^|\n)decide: refused - ', s): continue
            refused += 1; who.add(p)
            held = [n for n, q in CAUSES if re.search(q, s)] or ['another cause']
            every.update(held)
            if len(held) > 1: continue
            alone[held[0]] += 1
            if held[0].startswith('history') and int(re.sub(r'\D', '', task.split()[-1]) or 0) % 5: ended['history entries, no reviewer to read the answer'] += 1
            if held[0].startswith('the form of a deferral') and set(re.findall(r'\.md:\d+: \[([^\]]*)\]', s)) == {'no order'}: ended['a deferral with no order alone'] += 1
print(f'{runs} runs, {refused} refused, in {len(who)} builders')
for n, k in every.most_common(): print(f'{k:4} {alone[n]:4} alone  {n}')
print('ended by S1839, of those alone:', dict(ended))
