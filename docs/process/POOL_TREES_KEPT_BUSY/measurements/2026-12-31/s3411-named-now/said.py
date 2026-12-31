"""What became of each task `make pool-start` named with no pause standing, by the lane's log since the UTC time given."""
import json
import subprocess
import sys

since = sys.argv[1] if len(sys.argv) > 1 else ""
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
asks, starts = [], []
for line in open(common + "/karo-lane/lane.jsonl", encoding="utf-8"):
    if '"run-named"' not in line and '"run-dispatch"' not in line:
        continue
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("utc", "") < since:
        continue
    if row.get("move") == "run-named" and "said" in row:
        asks.append(row)
    elif row.get("move") == "run-dispatch":
        starts.append((row["utc"], row.get("task", "")))
unbuilt = passed = 0
for ask in asks:
    for name, said in zip(ask["tasks"], ask["said"]):
        own = [u for u, t in starts if t == name and u >= ask["utc"]]
        if " - started, in " in said and not own:
            unbuilt += 1
        # another task, no repair and not named beside it, given a builder before one that waited for a free builder alone
        if "no free builder can take it" in said:
            end = min(own, default="9")
            passed += any(ask["utc"] < u < end and "(repair" not in t and t not in ask["tasks"] for u, t in starts)
print(f"named tasks passed by another's start: {passed}")
print(f"said to be started with no builder: {unbuilt}")
print(f"asks with no pause: {len(asks)}")
