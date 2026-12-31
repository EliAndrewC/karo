# What the md-links scan meets in hidden folders below the trees it reads (S3279): the runs since a time whose reds name
# one, in the lanes' logs and the sessions' transcripts, the tracked pages in one, which it passes over, and the pages of one tree on disk that it passes over. Writes nothing.
# Use: hidden.py <start time> <tree>
import datetime, glob, json, os, re, subprocess, sys

ROOTS = ('docs', '.settings', '.tooling/logs', 'pool', 'map-data')
HIDDEN = re.compile(r'^(?:%s)/(?:[^/]+/)*\.[^/]+/(?:[^/]+/)*[^/]+\.md$' % '|'.join(map(re.escape, ROOTS)))
RED = re.compile(r'(\S+\.md):\d+: \S+ resolves to no file from the page')
start = datetime.datetime.fromisoformat(sys.argv[1].replace('Z', '+00:00')).timestamp()
tree = sys.argv[2]

logs = [p for g in ('/karo/.git', '/diagram/.git') for p in glob.glob(g + '/karo-lane/attempts/*')
        if os.path.isfile(p) and os.path.getmtime(p) >= start]
# grep picks the few transcripts that hold a red at all: read whole in Python, a week of them took over two minutes
folder = os.path.expanduser('~/.claude/projects')
day = datetime.datetime.fromtimestamp(start).isoformat()
found = subprocess.run(['find', folder, '-name', '*.jsonl', '-newermt', day, '-exec', 'grep', '-lF', 'resolves to no file from the page', '{}', '+'],
                       capture_output=True, text=True)
talks = found.stdout.splitlines()


def hidden(text):
    # a transcript names a page as the tool printed it, after the scan's name, so the match is on the page alone
    return sorted({m for m in RED.findall(text) if HIDDEN.match(m)})


reds = [(p, m) for p in logs for m in [hidden(open(p, errors='replace').read())] if m]
for p in talks:
    for line in open(p, errors='replace'):
        if 'resolves to no file from the page' not in line:
            continue
        entry = json.loads(line)
        # a tool's result alone: what a session wrote or read about a red is no run
        if entry.get('type') != 'user' or datetime.datetime.fromisoformat(entry['timestamp'].replace('Z', '+00:00')).timestamp() < start:
            continue
        m = hidden(json.dumps(entry['message']).replace('\\n', '\n'))
        if m:
            reds.append((p + ' ' + entry['timestamp'], m))
tracked = [t for t in subprocess.run(['git', '-C', tree, 'ls-files', '*.md'], capture_output=True, text=True, check=True).stdout.splitlines()
           if HIDDEN.match(t)]
passed = [r for root in ROOTS for d, _, fs in os.walk(os.path.join(tree, root)) for f in fs
          for r in [os.path.relpath(os.path.join(d, f), tree)] if HIDDEN.match(r)]
print(f'logs read: {len(logs)}, transcripts that hold a red: {len(talks)}')
for p, m in reds:
    print('red', p, *m)
for t in tracked:
    print('tracked', t)
for r in passed:
    print('passed over', r)
print(f'runs red in hidden folders: {len(reds)}')
print(f'tracked pages passed over: {len(tracked)}')
print(f'pages passed over: {len(passed)}')
