#!/usr/bin/env python3
# How many filed tasks the daily runs called no help at their first reading, though the figure varied by more than half of what it was, and how
# many runs were begun. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
rows = [json.loads(l) for l in open(common + "/karo-lane/process-review.jsonl") if l.strip()]
runs = [r for r in rows if r.get("n") == 0]
seen, at_once, waiting = set(), 0, 0
for r in runs:
    for t in r.get("landed") or []:
        counted = r["run"] >= since
        waiting += counted and t["helped"] is None
        at_once += counted and t["helped"] is False and t["mark"] not in seen and t["varies"] > t["before"] / 2
        seen.add(t["mark"])
print("called no help at once:", at_once)
print("readings not settled:", waiting)
print("runs begun:", sum(r["run"] >= since for r in runs))
