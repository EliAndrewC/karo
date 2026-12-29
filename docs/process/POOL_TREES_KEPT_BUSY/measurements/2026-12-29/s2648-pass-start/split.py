# WHERE A START'S SECONDS GO (S2648): `python3 split.py <from> <to>`, ISO UTC, run in any tree of the clone. The pool log's `take` line has
# the time its brief began, a dispatch's `utc` the time its pass began, and its output file's name the time its builder was launched.
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path
from statistics import median

COMMON = Path(subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip())


def secs(t):
    return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()


def lines(path):
    with open(path, errors="replace") as log:
        for text in log:
            try:
                yield json.loads(text)
            except ValueError:
                continue


low, high = secs(sys.argv[1]), secs(sys.argv[2])
takes = {}
for line in lines(COMMON / "builder-pool.log"):
    if line.get("event") == "take":
        takes.setdefault((line["tree"], line["detail"]), []).append(secs(line["utc"]))
starts = []
for line in lines(COMMON / "karo-lane/lane.jsonl"):
    if line.get("move") == "run-dispatch":
        day, h, m, s = re.search(r"-(\d{4}-\d\d-\d\d)T(\d\d)(\d\d)(\d\d)Z", line["agent_log"]).groups()
        at = secs(f"{day}T{h}:{m}:{s}Z")
        took = [t for t in takes.get((line["builder"], line["task"]), []) if at - 600 < t <= at + 1]
        if low < at < high and took:
            starts.append((at, secs(line["utc"]), took[-1]))
starts.sort()
first, briefs, later, seen = [], [], [], {}
for at, began, took in starts:
    briefs.append(at - took)
    if began in seen:
        later.append(took - seen[began])
    else:
        first.append(took - began)
    seen[began] = took
for name, found in (("a pass's start to its first brief", first), ("a brief's start to its launch", briefs), ("one brief's start to the next in a pass", later)):
    found.sort()
    if found:
        print(f"{name}: median {median(found):.0f} s, 90% within {found[int(len(found) * 0.9)]:.0f} s, of {len(found)}")
