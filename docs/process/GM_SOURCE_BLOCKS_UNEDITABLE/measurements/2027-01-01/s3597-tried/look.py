# S3597: how the guard of SOURCE blocks does since a time: shell writes it refused a day, the edits it tried and let pass, and the block
# texts of the commit that stood on develop at that time which no file of develop holds now, each named.
# ARGS: the start.
import glob, json, os, re, subprocess, sys
from datetime import datetime, timezone
start = sys.argv[1] if 'T' in sys.argv[1] else sys.argv[1] + 'T00:00:00Z'
from_ = datetime.fromisoformat(start.replace('Z', '+00:00'))
refused = passed = 0
seen = set()
for f in glob.glob(os.path.expanduser('~/.claude/guard-log/guard-log*index.v1.jsonl')):
    for line in open(f, errors='replace'):
        if '"source-block"' not in line:
            continue
        d = json.loads(line)
        if d['n'] in seen or d['g'] != 'source-block' or datetime.fromisoformat(d['u'].replace('Z', '+00:00')) < from_:
            continue
        seen.add(d['n'])
        refused += 'blocked/gm-source-block-shell' in d['l']
        passed += 'passed/gm-source-block-kept' in d['l']
OPEN = re.compile(r'(?im)^[ \t]*<!--\s*SOURCE: GM NOTES')
CLOSE = re.compile(r'(?i)<!--\s*END SOURCE\s*-->')
def git(*a):
    return subprocess.run(['git', *a], capture_output=True, text=True, errors='replace').stdout
def blocks(rev):
    found = {}
    for f in git('grep', '-lE', r'^[[:space:]]*<!--[[:space:]]*SOURCE: GM NOTES', rev, '--', ':!*.rs').splitlines():
        text = git('show', f)
        for m in OPEN.finditer(text):
            end, after = CLOSE.search(text, m.end()), OPEN.search(text, m.end())
            closed = end and not (after and after.start() < end.start())
            found[text[m.start():end.end()] if closed else text[m.start():].split('\n\n')[0]] = f
    return found
then = git('rev-list', '-1', '--before=' + start, 'develop').strip()
before, now = blocks(then), blocks('develop')
gone = [b for b in before if b not in now]
days = max((datetime.now(timezone.utc) - from_).total_seconds() / 86400, 0.01)
print(f'REFUSED A DAY {refused / days:.1f}')
print(f'TRIED AND PASSED {passed}')
print(f'BLOCK TEXTS GONE {len(gone)} of {len(before)}')
for b in gone:
    print(before[b], repr(b[:160]))
