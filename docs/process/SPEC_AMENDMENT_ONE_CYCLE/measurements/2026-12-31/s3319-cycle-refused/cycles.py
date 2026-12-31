# Counts the spec cycles the lane's runner started since a time, those that ended with no line of report, and those started beside another.
import glob
import json
import subprocess
import sys

start = sys.argv[1]
common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True
).stdout.strip()
rows = {}
for path in glob.glob(f"{common}/karo-lane/lane*.jsonl"):
    with open(path, encoding="utf-8") as f:
        for line in f:
            if '"spec-cycle-' in line:
                row = json.loads(line)
                if row.get("event") == "move" and row["utc"] >= start:
                    rows[line] = row
started = silent = beside = 0
running = set()
for row in sorted(rows.values(), key=lambda r: r["utc"]):
    if row["move"] == "spec-cycle-started":
        started += 1
        beside += row["feature"] in running
        running.add(row["feature"])
    elif row["move"] == "spec-cycle-ended":
        running.discard(row["feature"])
        silent += "no line of report" in row["said"]
print(f"cycles with no line of report: {silent}")
print(f"cycles started beside one of the same feature: {beside}")
print(f"cycles started: {started}")
