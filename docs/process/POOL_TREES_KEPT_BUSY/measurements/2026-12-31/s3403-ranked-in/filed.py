# finds how long a builder's place stands free after a hand-in that files or edits a task, beside one that only closes its own, since the time given
import datetime as D
import json
import statistics
import subprocess
import sys
from pathlib import Path

git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
secs = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
start = secs(sys.argv[1])
common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())

pool = []
for line in (common / "builder-pool.log").open(encoding="utf-8", errors="replace"):
    try:
        d = json.loads(line)
        at = secs(d["utc"])
    except (ValueError, KeyError):
        continue
    if at >= start and d.get("event") in ("release", "take") and "light" not in d["tree"]:
        pool.append((at, d["event"]))
moves = []
for line in (common / "logs/refs/heads/staging").open(encoding="utf-8", errors="replace"):
    was, now, rest = line.split(" ", 2)
    at = int(rest.split(">", 1)[1].split()[0])
    if at >= start - 2:
        moves.append((at, was, now))


def files_or_edits(was, now):
    # as the runner reads the move (`changes` of policy/sweep.rs): work in a closed folder or among measurements is no open work
    lines = [l.split("\t") for l in git("diff", "--name-status", "--no-renames", was, now, "--", "specs").splitlines()]
    lines = [(s, p) for s, p in lines if not {"closed", "measurements"} & set(p.split("/"))]
    homes = {p.rsplit("/", 1)[0].removesuffix("/tasks") for s, p in lines if s == "D"}
    plan = lambda p: p.rsplit("/", 1)[0] in homes and p.rsplit("/", 1)[1] in ("plan.md", "plan-done.md")
    return any(s != "D" and not plan(p) for s, p in lines)


# the trees outnumber the builders, so a take in any tree goes to the place freed last, as in s3377-kept-ranking/parts.py
open_, gaps, other = [], {True: [], False: []}, 0
for at, event in pool:
    if event == "release":
        open_.append(at)
    elif open_:
        free = open_.pop()
        move = next(((w, n) for t, w, n in reversed(moves) if 0 <= free - t <= 2), None)
        # past five minutes no task could start, which no ranking mends
        if at - free > 300:
            continue
        if move is None:
            other += 1
        else:
            gaps[files_or_edits(*move)].append(at - free)

p90 = lambda v: sorted(v)[min(len(v) - 1, int(0.9 * len(v)))]
for files, name in ((True, "filing or editing a task"), (False, "closing its own task alone")):
    v = gaps[files]
    print(f"places freed by a hand-in {name}: {len(v)}")
    if v:
        print(f"  place free to tree taken, {name}: median {statistics.median(v):.0f} s, 90th percentile {p90(v):.0f} s")
print(f"places freed by no hand-in: {other}")
