# Counts the crates that builders' coverage compiles made again: python3 -I cover.py <since ISO UTC> [<until ISO UTC>] [<task>]
# For each crate of a `cover-build` line of the event log, by the tree and the kind of crate, its text beside that of the coverage compile before
# it: with the same text, and why cargo made it again. A count apart from `recompiled.rs`, which also reads the libraries under each crate.
import collections, json, sys
since, until, task = (sys.argv[1:] + ['9', ''])[:3] if len(sys.argv) < 4 else sys.argv[1:4]
had, why, runs, crates = {}, collections.Counter(), 0, 0
rows = []
for l in open('/karo/.git/karo-events/standalone-tasks.jsonl', errors='replace'):
    if '"step":"cover-build"' in l[:400]:
        rows.append(json.loads(l))
for d in sorted(rows, key=lambda d: d['t0']):
    told = since <= d['t0'] < until and d.get('sid') and task in ('', d.get('task'))
    made = [u for u in d.get('units') or [] if u.get('secs')]
    runs += bool(told and made)
    for u in made:
        key = (d['clone'], u['crate'], u['kind'], u['profile'], tuple(u['features']))
        if told:
            crates += 1
            if key in had and had[key] == u.get('content'):
                why['a library under it' if u.get('why', '').startswith('dep ') else 'another reason'] += 1
        had[key] = u.get('content')
print('coverage compiles that made a crate:', runs)
print('crates they made:', crates, '- again with the same text:', sum(why.values()), dict(why))
