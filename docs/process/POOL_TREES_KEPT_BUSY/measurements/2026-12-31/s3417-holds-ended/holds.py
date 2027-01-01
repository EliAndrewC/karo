# Counts, since a time, the holds the ranking ended and those of them that had not come to their end, and the holds left past theirs.
import json
import subprocess
import sys
from datetime import datetime, timedelta, timezone


def when(text):
    try:
        at = datetime.fromisoformat(text.replace("Z", "+00:00"))
    except ValueError:
        return None
    return at if at.tzinfo else at.replace(tzinfo=timezone.utc)


start = when(sys.argv[1])
common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True
).stdout.strip()
ended, wrong = 0, []
with open(f"{common}/builder-pool.log", encoding="utf-8", errors="replace") as log:
    for line in log:
        if '"hold-lifted"' not in line:
            continue
        row = json.loads(line)
        # a line without `ends` is older than S3417 and does not say what ended its holds
        if when(row["utc"]) < start or "ends" not in row:
            continue
        for name, end in zip(row["names"], row["ends"]):
            ended += 1
            due = when(end)
            if "session" in end.split(", ") or (due and due > when(row["utc"])):
                wrong.append(name)
try:
    with open(f"{common}/pool-hold.json", encoding="utf-8") as file:
        held = json.load(file).get("tasks") or []
except FileNotFoundError:
    held = []
late = datetime.now(timezone.utc) - timedelta(hours=1)
past = [h["name"] for h in held if h.get("until") and when(h["until"]) < late]
print(f"holds ended before their end: {len(wrong)} {' '.join(wrong)}".rstrip())
print(f"holds left an hour past their time: {len(past)} {' '.join(past)}".rstrip())
print(f"holds ended by the ranking: {ended}")
