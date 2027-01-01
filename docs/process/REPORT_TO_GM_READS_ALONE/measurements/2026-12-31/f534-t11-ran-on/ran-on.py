# Counts, of the batches' run lines in the lane's log since a time, those that name what they ran on and those that do not.
# Usage: ran-on.py <ISO UTC>, in a tree of the repository.
import json
import subprocess
import sys

since = sys.argv[1]
ask = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(ask, capture_output=True, text=True, check=True).stdout.strip()
named = bare = miscounted = 0
with open(f"{common}/karo-lane/lane.jsonl", encoding="utf-8") as log:
    for line in log:
        if '"run"' not in line:
            continue
        row = json.loads(line)
        # a run that a second runner ended for a dead one names none, by design
        if row.get("event") != "run" or "batch" not in row or "adopted" in row or row["utc"] < since:
            continue
        if "ran_on" in row or "content" in row:
            named += 1
        else:
            bare += 1
        # `content` counts toward the batch's bar, so a green or a killed run never has it
        miscounted += "content" in row and row["code"] in (0, -1)
print(f"RUNS NAMING NO CONTENT {bare}")
print(f"RUNS NAMING THEIR CONTENT {named}")
print(f"RUNS WRONGLY COUNTED TOWARD THE BAR {miscounted}")
