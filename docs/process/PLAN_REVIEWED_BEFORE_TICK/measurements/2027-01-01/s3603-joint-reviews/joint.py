# Counts, in the plan review records since a day (the first word, YYYY-MM-DD...), the BLOCKED reviews of blocks of two tasks or more, the
# tasks they read, and how many of those a fault names and how many none does.
import glob
import json
import re
import subprocess
import sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
ID = re.compile(r"\b[ST]\d+[a-z]?\b")
RANGE = re.compile(r"\b[ST]\d+[a-z]?(?:\s+(?:to|through)\s+|-)[ST]\d+[a-z]?\b")
LEAD = re.compile(r"#{2,4}\s+([ST]\d+[a-z]?(?:(?:,\s*|\s+and\s+)[ST]\d+[a-z]?)*)")
reviews = read = held = loose = 0
for path in sorted(glob.glob(f"{common}/karo-plan-reviews/*.json")):
    with open(path, encoding="utf-8") as f:
        record = json.load(f)
    for row in record.get("block_reviews") or []:
        if row.get("verdict") != "BLOCKED" or row.get("tasks") or str(row.get("reviewed", "")) < since:
            continue
        leads = [LEAD.match(key) for key in row["blocks"]]
        tasks = {t for m in leads if m for t in ID.findall(m[1])}
        if len(tasks) < 2:
            continue
        faults = []
        for d in row["decisions"]:
            if d.get("ruling") == "NOT LEGITIMATE":
                words = "\n".join(str(d.get(k) or "") for k in ("id", "summary", "why"))
                faults.append(set(ID.findall(RANGE.sub("", words))) & tasks)
        reviews += 1
        read += len(tasks)
        whole = not faults or not all(faults)
        loose += whole
        held += len(tasks) if whole else len(set().union(*faults))
print(f"joint BLOCKED reviews: {reviews}")
print(f"tasks they read: {read}")
print(f"tasks held: {held}")
print(f"tasks let go: {read - held}")
print(f"reviews that hold every task for a fault that names none: {loose}")
