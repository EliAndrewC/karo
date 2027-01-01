# Counts the rounds of waits among the open tasks' files at one commit of staging an hour since <start> that the runner's sweep never
# logged, and the rounds it told twice while they stood: python3 untold.py <start, UTC>
import json
import re
import subprocess
import sys

START = sys.argv[1]


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, errors="replace").stdout


def waits_at(rev):
    on, task = {}, None
    paths = ["specs/open/features/*/tasks/F*", "specs/open/standalone-tasks"]
    for line in git("grep", "-h", "-E", "^(id|waits-on):", rev, "--", *paths).split("\n"):
        key, _, said = line.partition(":")
        if key == "id":
            task = said.strip()
        elif key == "waits-on" and task:
            on[task] = [w for w in re.split(r"[,\s]+", said) if w]
    return on


def round_of(task, on):
    ways, seen = [(w, {task, w}) for w in on[task]], set()
    while ways:
        here, way = ways.pop()
        if here == task:
            return way
        if here not in seen:
            seen.add(here)
            ways += [(w, way | {w}) for w in on.get(here, [])]
    return None


hours = {}
for line in git("log", "--first-parent", f"--since={START}", "--format=%H %cI", "staging").split("\n"):
    if line:
        sha, at = line.split()
        hours.setdefault(at[:13], sha)
rounds = set()
for sha in hours.values():
    on = waits_at(sha)
    rounds |= {frozenset(way) for way in (round_of(t, on) for t in on) if way}
common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
logged, twice, last = [], 0, set()
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if '"run-round"' in line:
            row = json.loads(line)
            now = set(row.get("rounds", []))
            if row["utc"] >= START:
                logged += [set(r.split()) for r in now]
        elif '"owed"' in line and "tasks wait on each other" in line:
            row = json.loads(line)
            if row["utc"] >= START:
                said = row["line"].split(": ", 2)[2].split(" - break")[0].split("; ")
                twice += sum(1 for s in said if s in last)
                last = set(said)
untold = [r for r in rounds if not any(r & told for told in logged)]
print(f"commits read: {len(hours)}")
for r in untold:
    print("  " + " ".join(sorted(r)))
print(f"rounds of waits on staging that the sweep never logged: {len(untold)}")
print(f"rounds told twice running: {twice}")
print(f"rounds the sweep logged: {len(set(frozenset(r) for r in logged))}")
