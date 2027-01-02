# Finds the longest time a page session and its agents all wrote nothing while the session's runner lived: the gaps between all their messages.
import datetime, glob, json, os, re

ROOT = os.path.expanduser("~/.claude/projects/")
RUNS = "/diagram/.git/page-sessions/"


def when(s):
    return datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


sids = set()
for log in glob.glob(RUNS + "run-*.log"):
    sids |= set(re.findall(r"^started (\S+)", open(log, errors="replace").read(), re.M))
gaps, read = [], 0
for sid in sids:
    own = glob.glob(f"{ROOT}*/{sid}.jsonl")
    if not own:
        continue
    read += 1
    times = set()
    for path in own + glob.glob(f"{ROOT}*/{sid}/subagents/**/*.jsonl", recursive=True):
        times |= {when(t) for t in re.findall(r'"timestamp":\s*"(20[^"]+Z)"', open(path, errors="replace").read())}
    ordered = sorted(times)
    gaps += [(round(b - a), sid, datetime.datetime.fromtimestamp(a, datetime.timezone.utc).isoformat()[:16]) for a, b in zip(ordered, ordered[1:])]
gaps.sort(reverse=True)
print(f"page sessions started: {len(sids)}, with a transcript: {read}, gaps: {len(gaps)}")
for bound in (600, 900, 1200, 1800, 3600):
    print(f"over {bound} s: {sum(g[0] > bound for g in gaps)}")
for g in gaps[:25]:
    print(*g)
