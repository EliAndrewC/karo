# Counts what make ttt told wrongly before S3234: python3 -I count.py <since ISO UTC> <until ISO UTC>
# Commands of builders' transcripts that ask `make builder-done`: how many only bring work onto staging, and of which tasks; and of the
# event logs' runs of a builder's session, how many hold a compile that failed and how many of those runs hold no compile that the log counts.
import collections, glob, json, os, re, sys
since, until = sys.argv[1:3]
def rows(pattern, words):
    for f in glob.glob(pattern, recursive=True):
        if os.path.getmtime(f) < __import__('datetime').datetime.fromisoformat(since.replace('Z', '+00:00')).timestamp():
            continue
        for l in open(f, errors='replace'):
            if any(w in l for w in words):
                try:
                    yield json.loads(l)
                except ValueError:
                    pass
home = os.path.expanduser('~/.claude/projects/')
kinds, tasks, seen = collections.Counter(), collections.defaultdict(list), set()
for r in rows(home + '-karo--worktrees-*/*.jsonl', ['builder-done']):
    at = r.get('timestamp', '')
    if not since <= at < until or r.get('type') != 'assistant':
        continue
    for b in r['message'].get('content') or []:
        if b.get('type') != 'tool_use' or b['name'] != 'Bash' or b['id'] in seen:
            continue
        seen.add(b['id'])
        command = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", '', b['input']['command'], flags=re.S)
        asks = re.findall(r'(?:^|[;&|\n(]|timeout \d+)\s*((?:\w+=\S+ )*make builder-done[^;&|\n]*)', command)
        onto = [a for a in asks if 'ONTO_STAGING=' in a]
        if asks:
            kinds['only brings' if len(onto) == len(asks) else 'both' if onto else 'hands in'] += 1
        for a in onto:
            tasks[re.search(r'T=(\S+)', a)[1] if 'T=' in a else '?'].append(at[:19])
print(dict(kinds))
for t, all in sorted(tasks.items(), key=lambda x: x[1]):
    print(' ', t, *all)
runs, lines = collections.defaultdict(list), set()
for d in rows('/karo/.git/karo-events/**/*.jsonl', ['"build"']):
    key = (d.get('run'), d.get('t0'), d.get('step'))
    if d.get('ev') == 'Phase' and d.get('step') == 'build' and d.get('sid') and d.get('run') and key not in lines and since <= d['t0'] < until:
        lines.add(key)
        runs[d['run']].append(d)
broke = [v for v in runs.values() if any(d['code'] for d in v)]
none = [v for v in broke if not any(d.get('compiled') for d in v)]
print(len(runs), 'runs with a compile,', len(broke), 'with one that failed,', len(none), 'of those with no compile that was counted')
