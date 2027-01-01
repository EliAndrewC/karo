# prints how many starts of the runner met a live builder in their own tree, and how many stopped tasks it started again, since the time given
import datetime as D
import json
import subprocess
import sys
from pathlib import Path


def when(text):
    return D.datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


start = when(sys.argv[1])
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
rows = []
for line in (common / "karo-lane" / "lane.jsonl").open(encoding="utf-8", errors="replace"):
    if '"run-dispatch"' not in line and '"run-refused"' not in line:
        continue
    try:
        d = json.loads(line)
        if when(d["utc"]) >= start:
            rows.append(d)
    except (ValueError, KeyError):
        continue
met = [d for d in rows if d.get("move") == "run-refused" and "a builder already works" in d.get("said", "")]
again = [d for d in rows if d.get("move") == "run-dispatch" and d.get("before")]
beside = {d["utc"] for d in again} & {d["utc"] for d in rows if d.get("move") == "run-dispatch" and not d.get("before")}
print(f"starts refused for a live builder in their tree: {len(met)}")
print(f"stopped tasks started again: {len(again)}")
print(f"passes that started a new task too: {len(beside)}")
