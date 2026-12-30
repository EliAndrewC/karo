# S3012: of the builders told by a check or a hand-in what their process change lacks: how many were told of a clock field, and after what.
# usage: python3 -I owed.py <SINCE iso> <UNTIL iso>   (reads the transcripts; a session is one builder run; told = in a command's output)
import collections as C, glob, json, os, re, sys
a, b = sys.argv[1:3]
MARK = 'is a change to our process by its field `rule`, and its work lacks: '
KINDS = (('trigger', r'a trigger \{|a trigger, its figures'), ('entry', r'an entry in docs/process'), ('citation', r'a line `PROCESS:'),
         ('command', r'a command for `'), ('ongoing', r'`"ongoing": true` in its trigger'), ('share', r'"past_cases": "[^<]*"` in its trigger'),
         ('clock', r'reads? as a clock time'))
sums, n, late, form, runs = C.Counter(), 0, 0, 0, C.Counter()
for f in glob.glob(os.path.expanduser('~/.claude/projects/*karo*/**/*.jsonl'), recursive=True):
    if os.path.getmtime(f) < __import__('datetime').datetime.fromisoformat(a.replace('Z', '+00:00')).timestamp(): continue
    told, shown, asked = [], False, {}
    for l in open(f, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if not a <= (d.get('timestamp') or '') < b: continue
        for x in (d.get('message') or {}).get('content') or []:
            if not isinstance(x, dict): continue
            if x.get('type') == 'tool_use': asked[x['id']] = str(x['input'].get('command', ''))
            if x.get('type') != 'tool_result' or not re.search(r'make (-\S+ )*(builder-checks|builder-done)', asked.get(x.get('tool_use_id'), '')):
                if x.get('type') == 'tool_result' and 'The trigger to add to `triggers`' in json.dumps(x.get('content')): shown = True
                continue
            c = x.get('content'); c = c if isinstance(c, str) else ''.join(y.get('text', '') for y in c or [])
            lines = [s for s in c.splitlines() if MARK in s]
            if lines: told.append({k for k, q in KINDS if any(re.search(q, s) for s in lines)})
    if not told: continue
    n += 1; every = set().union(*told)
    for k in every: sums[k] += 1
    late += bool(every - told[0]); runs[len(told)] += 1
    form += 'clock' in every and (shown or 'trigger' in told[0])
print(f'{n} sessions told that a process change lacks something, {late} of them of a kind the first telling did not name')
for k, _ in KINDS: print(f'{k}: {sums[k]}')
print(f"of the {sums['clock']} told of the clock field, {form} had been given a trigger's form without it")
print('tellings a session:', dict(sorted(runs.items())))
