# The runs of the Rust checks in the builders' trees that ended before their compile did, then were asked again by the same session, with
# what lies between by its transcript: a code edit, or none; `toml`, a manifest edited since the last whole compile; `lock`, a
# `git status` that shows `rust/Cargo.lock` modified. Read-only. See results.md.
#   python3 -I ended.py <FROM, UTC> <TO, UTC> <the clone's karo-events directory>...
import collections, glob, json, os, re, sys

FROM, TO, DIRS = sys.argv[1], sys.argv[2], sys.argv[3:]
HELD = ('rust-test', 'builder-checks', 'crate-checks')
BEFORE = ('slot-tell', 'slot-wait', 'shared-began', 'lock-wait', 'slot-small')
WRITES = re.compile(r"sed -i|python3|perl -[0-9p]*i|cat *>+ *(?!/tmp)|git (mv|checkout|reset|apply|merge|rebase|commit|restore|rm|stash)"
                    r"|tee |builder-done|lint-fix|\brm |\bmv |\bcp ")
BESIDE = re.compile(r'/(specs|docs)/|/rust/.*(CLAUDE\.md|/guide/[^/]*\.md)$')

runs = collections.defaultdict(set)
for d in DIRS:
    for f in glob.glob(d + '/*.jsonl'):
        for line in open(f, errors='replace'):
            if '"src":"rust"' not in line or '"run":' not in line:
                continue
            e = json.loads(line)
            tree = re.search(r'/\.worktrees/(b\d+)$', e.get('clone') or '')
            if tree and FROM <= e['t'] < TO and e.get('make') in HELD:
                runs[e['run'], tree[1], e['make'], e.get('sid')].add((e['t'], e['t0'], e['step'], e['code']))
asked = collections.defaultdict(list)
for (run, tree, make, sid), steps in runs.items():
    asked[tree, make, sid].append((min(s[1] for s in steps), run, sorted(steps)))
logs = {os.path.basename(p)[:-6]: p for p in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl'))}

def turns(sid):
    out = []
    for line in open(logs[sid], errors='replace') if sid in logs else ():
        d = json.loads(line) if 'tool_' in line else {}
        content = (d.get('message') or {}).get('content')
        for x in content if isinstance(content, list) and 'timestamp' in d else ():
            if x.get('type') in ('tool_use', 'tool_result'):
                out.append((d['timestamp'], x.get('name'), x.get('input') or {}, json.dumps(x.get('content'))))
    return out

count = collections.Counter()
for (tree, make, sid), mine in sorted(asked.items(), key=lambda a: min(a[1])[0]):
    mine.sort()
    seen = None
    for (began, run, steps), after in zip(mine, mine[1:]):
        if not (steps[-1][2] in BEFORE or (steps[-1][2] == 'build' and steps[-1][3] == 143)):
            continue
        seen = turns(sid) if seen is None else seen
        built = max([m[0] for m in mine if m[0] < began and any(s[2] == 'build' and s[3] == 0 for s in m[2])] or [''])
        edit = toml = lock = False
        for t, name, given, reply in seen:
            words = json.dumps(given)
            wrote = name in ('Edit', 'Write') or (name == 'Bash' and WRITES.search(given.get('command', '')))
            toml |= bool(wrote and built < t < began and 'Cargo.toml' in words)
            if began < t < after[0]:
                path = given.get('file_path', '')
                edit |= bool(wrote and (name == 'Bash' or ('/.worktrees/' in path and not BESIDE.search(path))))
                lock |= 'M rust/Cargo.lock' in reply
        kind = ('edit' if edit else 'none') + (' toml' if toml else '') + (' lock' if lock else '')
        count[kind] += 1
        if 'toml' in kind and ('none' in kind or 'lock' in kind):
            print(began[:19], tree, make, run, 'asked again', after[0][11:19], kind)
print(len(runs), 'runs;', dict(count))
