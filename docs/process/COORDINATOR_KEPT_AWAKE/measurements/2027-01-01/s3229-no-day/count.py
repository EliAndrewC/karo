# Counts, since a time, the filings of the runner refused for want of a NOT_BEFORE answer (DAY), and those refused for the answer given (BADNO).
import json, subprocess, sys
from datetime import datetime

common = subprocess.check_output(["git", "rev-parse", "--git-common-dir"], text=True).strip()
start = sys.argv[1]
since = datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
day = bad = 0
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for text in log:
        try:
            row = json.loads(text)
        except ValueError:
            continue
        said = str(row.get("line", ""))
        if row.get("event") != "owed" or "could not be filed" not in said:
            continue
        if float(row.get("at") or 0) < since:
            continue
        if "NOT_BEFORE='<a UTC time" in said or "no builder is kept from it till then" in said:
            day += 1
        if "is no UTC time" in said or "NOT_BEFORE= given beside" in said:
            bad += 1
print(f"DAY {day}\nBADNO {bad}")
