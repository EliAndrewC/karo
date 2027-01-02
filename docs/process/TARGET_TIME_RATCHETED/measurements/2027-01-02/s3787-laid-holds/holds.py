# Counts, in the kept looks since a time, the finished tasks held off for another task, those told as held past its laying onto develop, and those told as not held.
import bisect
import calendar
import json
import subprocess
import sys
import time
from pathlib import Path


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True).stdout


def at(utc):
    return calendar.timegm(time.strptime(utc[:19], "%Y-%m-%dT%H:%M:%S"))


def files(said):
    key, out = "", []
    for w in said.replace(",", " ").split():
        if w[0] == "T" and w[1:].isdigit():
            out.append(f"F{key.split('-')[0]}.{w}.md" if key != "standalone" else f"{w}.md")
        elif w[0] in "SF" and w[1:2].isdigit():
            out.append(f"{w}.md")
        else:
            key = w
    return out


def first(states, commit, made):
    for t, rev in states[bisect.bisect_left(states, (made, "")):]:
        if subprocess.run(["git", "merge-base", "--is-ancestor", commit, rev], capture_output=True).returncode == 0:
            return t
    return float("inf")


since = sys.argv[1]
common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())
told = {}
for line in (common / "karo-lane/pace.jsonl").read_text(errors="replace").splitlines():
    v = json.loads(line)
    if v.get("utc", "") >= since:
        for t in v.get("tasks", []):
            for f in files(t["task"]):
                told[f] = (t["figures"].get("held-off-min", 0), t["figures"].get("between-builders-min", 0))
moves, laid, holds, ends = [], [], [], []
for line in (common / "karo-lane/lane.jsonl").read_text(errors="replace").splitlines():
    if '"run-early"' not in line and '"moved"' not in line and '"laid"' not in line:
        continue
    v = json.loads(line)
    if v["event"] in ("moved", "laid") and v.get("tier") == "check":
        (moves if v["event"] == "moved" else laid).append((at(v["utc"]), v.get("ran") or v["snapshot"]))
    elif v.get("move") == "run-early":
        for f in files(v["task"]):
            ends.append((at(v["utc"]), f))
            if v.get("after") and f in told:
                holds.append((at(v["utc"]), f, files(v["after"]), at(v["until"]) if v.get("until") else 0))
for line in (common / "builder-pool.log").read_text(errors="replace").splitlines():
    if '"brief"' in line:
        try:
            v = json.loads(line)
        except ValueError:
            # a line of the log cut short
            continue
        if v.get("event") == "brief" and not v.get("repair"):
            ends.extend((at(v["utc"]), f) for f in files(v.get("detail") or ""))
closed = {}
if holds:
    asked = ["--no-merges", f"--since={min(h[0] for h in holds) - 86400}", "--no-renames", "--diff-filter=D", "--format=%x01%H %ct %s"]
    for block in git("log", "develop", *asked, "--name-only", "--", "specs/open").split("\x01")[1:]:
        head, *paths = block.strip().split("\n")
        commit, made, subject = head.split(" ", 2)
        for p in paths:
            if "/closed/" not in p:
                closed.setdefault(p.rsplit("/", 1)[-1], []).append((commit, int(made), subject))
read, past, untold = set(), [], []
for start, task, on, until in holds:
    if not all(f in closed for f in on):
        continue
    read.add(task)
    by_move = by_all = until
    for f in on:
        moved = min(first(moves, c, t) for c, t, _ in closed[f])
        own = [t for _, t, s in closed[f] if s.startswith("file-staged: staging's ")]
        by_move = max(by_move, moved)
        by_all = max(by_all, min([moved, *own, *(first(laid, c, t) for c, t, _ in closed[f])]))
    end = min([t for t, f in ends if f == task and t > start], default=float("inf"))
    held, lost = told[task]
    late, due = (min(by_move, end) - start) / 60, (min(by_all, end) - start) / 60
    if late - due > 5 and held >= late - 1:
        past.append((task, held, round(due, 1)))
    if 5 < due < float("inf") and held == 0 and lost > 5:
        untold.append((task, lost, round(due, 1)))
print(past, untold)
print(f"HELD-PAST-LAID {len(past)}")
print(f"HOLD-UNTOLD {len(untold)}")
print(f"HELD-FOR-A-TASK {len(read)}")
