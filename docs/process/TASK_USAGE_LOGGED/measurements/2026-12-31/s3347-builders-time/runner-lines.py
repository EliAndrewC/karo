# How many lines on its empty places the lane's runner wrote in an hour, from the time given to now (S3347: each now tells what the tasks left stand on,
# so one is written as those numbers change too).
import datetime
import json
import subprocess
import sys

at = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
since, now = at(sys.argv[1]), datetime.datetime.now(datetime.timezone.utc)
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
n = 0
with open(f"{common}/karo-lane/lane.jsonl", encoding="utf-8") as log:
    for line in log:
        if '"run-places"' in line and since <= at(json.loads(line)["utc"]) <= now:
            n += 1
print(f"lines on empty places an hour: {n / max((now - since).total_seconds() / 3600, 1):.1f}")
