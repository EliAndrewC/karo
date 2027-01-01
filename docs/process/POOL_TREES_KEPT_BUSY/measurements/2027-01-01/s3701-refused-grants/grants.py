# Counts, since <start>, the restart grants whose brief was refused and what came of them: python3 grants.py <start, UTC>
import datetime
import json
import subprocess
import sys

START = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()


def age(utc):
    return datetime.datetime.now(datetime.timezone.utc).timestamp() - datetime.datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


tries, resumed, woken, grants = {}, set(), {}, 0
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if '"restart-brief"' not in line and '"run-dispatch"' not in line and "not briefed again on" not in line:
            continue
        row = json.loads(line)
        if row["utc"] < START:
            continue
        if row.get("move") == "restart-brief":
            grants += 1
            tries.setdefault(row["of"], []).append(row)
        elif row.get("move") == "run-dispatch" and row.get("resumes"):
            resumed.add(row["resumes"])
        elif row.get("event") == "owed" and "not briefed again on" in row.get("line", ""):
            woken[row["task"]] = woken.get(row["task"], 0) + 1
# a refused grant is still owed, and overdue where no try of it was made in the last ten minutes
stuck = [of for of, rows in tries.items() if rows[-1].get("retry") and of not in resumed and age(rows[-1]["utc"]) > 600]
again = [t for t, n in woken.items() if n > 2]
print(f"refused grants owed and not tried for ten minutes: {len(stuck)}")
print(f"tasks woken more than twice for a refused grant: {len(again)}")
print(f"grant tries logged: {grants}")
