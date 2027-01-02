# Counts the looks at a count of builders or places without the table of builds by length, and the builds' lines that do not say when they were short of a place.
#
# python3 -I looks.py <start, ISO UTC>: it reads the kept pages of the lane's trials and the build slots' log, and writes nothing.
import glob
import json
import os
import subprocess
import sys
from datetime import datetime

start = sys.argv[1]
since = datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
without = tables = 0
for page in glob.glob(f"{common}/karo-lane/trials/*-after.md"):
    if os.path.basename(page).split("-2")[0] not in ("builders", "compiler-places") or os.path.getmtime(page) < since:
        continue
    with open(page, encoding="utf-8") as text:
        held = "| ran, past its wait |" in text.read()
    tables += held
    without += not held
print("LOOKS WITHOUT THE TABLE", without)
print("LOOKS WITH THE TABLE", tables)
silent = told = longest = 0
for name in ("holds.1.jsonl", "holds.jsonl"):
    path = os.path.expanduser(f"~/.cache/karo-build-slots/{name}")
    if not os.path.exists(path):
        continue
    with open(path, encoding="utf-8") as log:
        for line in log:
            if '"Lack"' in line and json.loads(line)["t0"] >= start:
                says = '"at"' in line
                told += says
                silent += not says
                longest = max(longest, len(line))
print("PERCENT OF LACK LINES THAT DO NOT SAY WHEN", round(100 * silent / max(1, silent + told)))
print("LACK LINES THAT SAY WHEN", told)
print("LONGEST LACK LINE, BYTES", longest)
