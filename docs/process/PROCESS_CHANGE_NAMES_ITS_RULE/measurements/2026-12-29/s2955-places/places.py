# S2955: of the builders whose task names a rule: which of that rule's pages each read, and whether it wrote in that page too.
# runs.jsonl: TASK_USAGE_LOGGED's s2536-tokens/split.py <SINCE> <UNTIL> <runs.jsonl>
# usage: python3 -I places.py <runs.jsonl> <SINCE> <UNTIL> <tree>   (a call is told by its words; a page met only by a glob or a loop is not seen)
import collections as C, glob, json, re, sys
a, b, tree = sys.argv[2:5]
runs = [r for r in map(json.loads, open(sys.argv[1])) if a <= r['t0'] < b and r['who'] == 'builder' and r['task']]
WRITES = re.compile(r"sed -i|<<|open\([^)]*,\s*['\"][wa]|write_text|git mv|>>? *\S*docs/process|jq .*>")
PAGES = (('card', r'CLAUDE\.md'), ('history', 'history'), ('ident.json', r'ident\.json'))
table, sums, told, n = C.Counter(), C.Counter(), 0, 0
for r in runs:
    feature, task = r['task'][:2]
    f = glob.glob(f"{tree}/specs/*/standalone-tasks/{task}.md") + glob.glob(f"{tree}/specs/*/features/{feature}-*/tasks/F{feature}.{task}.md")
    rule = re.search(r'(?m)^rule: (.*)', open(f[0]).read()) if f else None
    own = set(re.findall(r'([A-Z][A-Z0-9_]{5,})\.[a-z]', rule[1])) if rule else set()
    if not own: continue
    n += 1; read, wrote, shown = set(), set(), False
    for l in open(r['f'], errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        for x in (d.get('message') or {}).get('content') or []:
            if not isinstance(x, dict): continue
            if x.get('type') == 'tool_result' and 'WHERE TO WRITE, with none of these pages' in json.dumps(x.get('content')): shown = True
            if x.get('type') != 'tool_use': continue
            s = x['input'].get('command') or x['input'].get('file_path') or ''
            if not any(o in s for o in own): continue
            writes = x['name'] in ('Edit', 'Write') or x['name'] == 'Bash' and WRITES.search(s)
            for page, q in PAGES:
                if re.search(q, s): (wrote if writes else read).add(page)
    told += shown
    for page, _ in PAGES: table[page, page in read, page in wrote] += 1
    sums['read its history or ident.json'] += bool(read & {'history', 'ident.json'})
    sums['read a page and never wrote in it'] += bool(read - wrote)
print(f'{n} builders whose task names a rule; {told} of them shown where to write')
for k, v in sums.items(): print(f'{v} of {n} ({100 * v / max(n, 1):.0f}%) {k}')
for page, _ in PAGES:
    r, w = table[page, True, True] + table[page, True, False], table[page, True, True]
    print(f'{page}: {r} read it, {w} of them wrote in it; {table[page, False, True]} wrote in it with no call that only read')
