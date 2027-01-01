#!/usr/bin/env python3
# Of the daily runs since a time: how many report texts on tasks lack the table of small changes' costs, how many rows of it lack their turns, tokens or minutes, and
# how many texts have it. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
at = pathlib.Path(common, "karo-lane/process-review.jsonl")
rows = [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []
without = lacking = told = 0
for run in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    for report in (r for r in run["reports"] if r["name"] == "tasks"):
        text = pathlib.Path(report["file"])
        if not text.is_file():
            continue
        head, found, table = text.read_text().partition("## What each change of 1 to 10 code lines cost")
        without += not found
        told += bool(found)
        cells = [[c.strip() for c in l.split("|")] for l in table.splitlines() if l.startswith("| ") and not l.startswith(("| task", "| the middle"))]
        # after the task and its lines: the minutes, the turns and the tokens
        lacking += sum("unknown" in c[3:6] for c in cells)
print("texts without the table:", without)
print("rows without minutes, turns or tokens:", lacking)
print("texts with the table:", told)
