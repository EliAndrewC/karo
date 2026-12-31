#!/usr/bin/env python3
# Of the follow-ups that looks filed since a time, how many were closed unbuilt: python3 -I closed.py FROM, a time in ISO form.
# A follow-up is a task file added to specs/open on staging with a `watch: look` line. One joined to another task is not counted as closed.
# Beside it, what the looks let go as too small since then, and those of them that a later look of the same change found a miss.
import json, re, subprocess, sys

FROM = sys.argv[1]

def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, check=False).stdout

added = git("log", "staging", f"--since={FROM}", "--no-renames", "--diff-filter=A", "--name-only", "--format=", "--", "specs/open/standalone-tasks/")
ids = {m.group(1) for m in re.finditer(r"/(S\d+)\.md$", added, re.M)}
now = git("grep", "-E", "^(watch: look |withdrawn: )", "staging", "--", "specs/open/standalone-tasks/", "specs/closed/standalone-tasks/")
looks, closed = set(), set()
for line in now.splitlines():
    m = re.match(r"staging:.*/(S\d+)\.md:(watch|withdrawn): (.*)", line)
    if not m or m.group(1) not in ids:
        continue
    if m.group(2) == "watch":
        looks.add(m.group(1))
    elif "joined to" not in m.group(3):
        closed.add(m.group(1))
closed &= looks
small, wrong, let_go = 0, 0, set()
rows = [json.loads(l) for l in git("grep", "-h", "-F", '"look"', "staging", "--", "docs/process/*/measurements/looks.jsonl").splitlines()]
for r in sorted(rows, key=lambda r: r["utc"]):
    for name, f in r.get("figures", {}).items():
        key = (r["task"], r["rule"], name)
        if f.get("stands") == "small" and f.get("read", "") >= FROM:
            small += 1
            let_go.add(key)
        elif key in let_go and f.get("stands") in ("missed", "damage"):
            wrong += 1
            let_go.discard(key)
share = 100 * len(closed) / len(looks) if looks else 0
print(f"FILED {len(looks)} CLOSED {len(closed)} SHARE {share:.0f} SMALL {small} LATER {wrong}")
