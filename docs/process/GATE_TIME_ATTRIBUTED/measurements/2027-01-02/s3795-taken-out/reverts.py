# S3795: how many landings the lane took out again since a time, and how many of their tasks another commit names after it: the changes
# that a size read from git would hold twice.
# ARGS: the start.
import re, subprocess, sys
start = sys.argv[1]
ask = ['git', 'log', '--since=' + start, '--format=%H%x1f%s', '--ignore-missing', 'develop', 'staging', 'HEAD']
rows = [l.split('\x1f', 1) for l in subprocess.run(ask, capture_output=True, text=True, check=True).stdout.splitlines()]
out = {}
for _, s in rows:
    m = re.match(r'eject: revert \S+ (.*?) ?\((\w+)\)', s)
    if m:
        out[m[2]] = re.findall(r'\b[ST]\d+[a-z]?\b', m[1])
again = 0
for sha, tasks in out.items():
    # a task's commit opens with the same number, the feature's before it
    names = [s for h, s in rows if h.startswith(sha)]
    lead = re.match(r'(?:standalone )?((?:\d+ )?[ST]\d+[a-z]?)', names[0]) if names else None
    again += bool(lead) and any(not h.startswith(sha) and re.match(r'(?:standalone )?' + re.escape(lead[1]) + r'\b', s) for h, s in rows)
print(f'TAKEN OUT {len(out)}')
print(f'LANDED AGAIN {again}')
