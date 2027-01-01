# counts the held trees that stood with no builder in them for a task, not a repair, how long each stood, and the moves of staging meanwhile
import datetime as D
import json
import statistics
import subprocess
import sys
from pathlib import Path

secs = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
start = secs(sys.argv[1])
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())


def rows(path, words):
    for line in path.open(encoding="utf-8", errors="replace"):
        if any(w in line for w in words):
            try:
                d = json.loads(line)
                at = secs(d["utc"])
            except (ValueError, KeyError):
                continue
            if at >= start:
                yield at, d


pool = list(rows(common / "builder-pool.log", ['"event":"brief"', '"event":"release"', '"event":"take"']))
ended = [r for r in rows(common / "karo-lane" / "lane.jsonl", ['"run-ended"']) if r[1].get("move") == "run-ended"]
# when staging was moved in this clone, by its own log
moves = [int(x.split("@{")[1].split("}")[0]) for x in git("reflog", "show", "--date=unix", "--format=%gd", "staging").split()]
moves = [m for m in moves if m >= start]
now = D.datetime.now(D.timezone.utc).timestamp()
stood = []
for at, e in ended:
    was = [r for r in pool if r[0] <= at and r[1].get("detail") == e["task"]]
    # released already, or a repair's
    if not was or was[-1][1]["event"] == "release" or any(r[1].get("repair") for r in was[-2:]):
        continue
    tree = was[-1][1]["tree"]
    end = next((t for t, d in pool if t > at and d["tree"] == tree), now)
    stood.append((at, end, e["task"], sum(at <= m < end for m in moves)))
spans = [b - a for a, b, *_ in stood]
# the time any of them stood, overlaps once, and the moves that fell in it
any_, upto = 0.0, 0.0
for a, b, *_ in sorted(stood):
    any_ += max(0.0, b - max(a, upto))
    upto = max(upto, b)
met = sum(any(a <= m < b for a, b, *_ in stood) for m in moves)
print(f"hours read {(now - start) / 3600:.1f}; builders ended {len(ended)}; left a tree held for a task {len(stood)}")
if spans:
    print(f"stood: median {statistics.median(spans) / 60:.1f} min, longest {max(spans) / 60:.1f} min; any of them, {any_ / 3600:.1f} h in all")
print(f"moves of staging {len(moves)}; while one stood {met}")
for a, b, t, n in stood[-12:]:
    print(D.datetime.fromtimestamp(a, D.timezone.utc).strftime("%m-%dT%H:%MZ"), t, f"{(b - a) / 60:.1f} min, {n} moves")
