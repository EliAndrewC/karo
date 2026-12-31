# prints how long a builder's place stands free: from each hand-in that frees a tree to the next task taking a tree of that name, since the time given
import datetime as D
import json
import statistics
import subprocess
import sys
from pathlib import Path

start = D.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())


def rows(path, word):
    for line in path.open(encoding="utf-8", errors="replace"):
        if word not in line:
            continue
        try:
            d = json.loads(line)
            at = D.datetime.fromisoformat(d["utc"].replace("Z", "+00:00")).timestamp()
        except (ValueError, KeyError):
            continue
        if at >= start:
            yield at, d


pool = [r for r in rows(common / "builder-pool.log", '"tree"') if r[1]["event"] in ("release", "take") and "light" not in r[1]["tree"]]
gaps = []
for i, (at, d) in enumerate(pool):
    if d["event"] == "release":
        taken = next((t for t, e in pool[i + 1 :] if e["event"] == "take" and e["tree"] == d["tree"]), None)
        # past five minutes no task could start, which no ranking mends
        if taken is not None and taken - at <= 300:
            gaps.append(taken - at)
moves = [d["move"] for _, d in rows(common / "karo-lane" / "lane.jsonl", '"run-') if d.get("move") in ("run-dispatch", "run-refused")]
starts = max(1, moves.count("run-dispatch"))
print(f"places filled again within 5 minutes: {len(gaps)}")
if gaps:
    print(f"median seconds from a place freed to its next task: {statistics.median(gaps):.1f}")
print(f"places filled within 10 seconds: {sum(g <= 10 for g in gaps)}")
print(f"briefs refused a hundred starts: {100 * moves.count('run-refused') / starts:.1f}")
