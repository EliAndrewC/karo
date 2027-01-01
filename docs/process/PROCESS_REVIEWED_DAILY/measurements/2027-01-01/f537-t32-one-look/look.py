#!/usr/bin/env python3
# Of the daily runs since a time: the most seconds by the clock that one took to gather its reports, how many gave a checklist no figures with a limit, and how
# many runs asked for them. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
at = pathlib.Path(common, "karo-lane/process-review.jsonl")
rows = [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []
most = without = asked = 0
for run in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    most = max(most, run["seconds"])
    asked += 1
    without += sum(s.startswith(("tasks:", "promotion:")) and "nothing ran" not in s for s in run["skipped"])
    for r in (r for r in run["reports"] if r["name"] in ("tasks", "promotion")):
        text = pathlib.Path(r["file"])
        without += text.is_file() and "THE FIGURES WITH A LIMIT" not in text.read_text()
print("seconds for the reports:", most)
print("checklists without their figures:", without)
print("runs that asked for them:", asked)
