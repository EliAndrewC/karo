# Finds the rounds of waits among the open tasks at one commit of staging an hour since <start>, and the stopped tasks whose second
# brief was refused with none started within the hour: python3 rounds.py <start, UTC> [<end, UTC>]
import datetime
import json
import re
import subprocess
import sys

START = sys.argv[1]
END = sys.argv[2] if len(sys.argv) > 2 else "2100-01-01T00:00:00Z"


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, errors="replace").stdout


def epoch(utc):
    return datetime.datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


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
    ways, seen = [(w, (task, w)) for w in on[task]], set()
    while ways:
        here, way = ways.pop()
        if here == task:
            return way
        if here not in seen:
            seen.add(here)
            ways += [(w, (*way, w)) for w in on.get(here, [])]
    return None


hours = {}
for line in git("log", "--first-parent", f"--since={START}", f"--until={END}", "--format=%H %cI", "staging").split("\n"):
    if line:
        sha, at = line.split()
        hours.setdefault(at[:13], (sha, at))
rounds, pairs = {}, set()
for sha, at in sorted(hours.values(), key=lambda h: h[1]):
    on = waits_at(sha)
    pairs |= {(t, w) for t, ws in on.items() for w in ws}
    for task in on:
        way = round_of(task, on)
        if way:
            rounds.setdefault(tuple(sorted(set(way))), (at, sha[:10], " -> ".join(way)))
common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
refused, started = [], []
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if "did not start" in line and '"owed"' in line:
            row = json.loads(line)
            if START <= row["utc"] < END and "brief of it again" in row.get("line", ""):
                refused.append((row["task"], row["utc"]))
        elif '"run-dispatch"' in line:
            row = json.loads(line)
            started.append((row.get("task"), epoch(row["utc"])))
left = [r for r in refused if not any(t == r[0] and 0 <= at - epoch(r[1]) < 3600 for t, at in started)]
print(f"commits read: {len(hours)}")
for at, sha, way in rounds.values():
    print(f"  {at} {sha} {way}")
print(f"rounds of waits that stood on staging: {len(rounds)}")
print(f"waits that stood, each counted once: {len(pairs)}")
for task, at in left:
    print(f"  {at} {task}")
print(f"second briefs refused: {len(refused)}, with no builder started by the runner within the hour: {len(left)}")
