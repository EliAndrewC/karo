#!/usr/bin/env python3
# Of the daily runs since a time: how many passed a one-line change that was not under the GM's minute with neither WRONG nor an open task named, how many report
# texts on tasks lack the part on such changes, and how many have it. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, re, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
at = pathlib.Path(common, "karo-lane/process-review.jsonl")
rows = [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []
passed = without = told = 0
for run in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    said = [r["answers"]["T12"] for r in rows if r["run"] == run["run"] and "T12" in r.get("answers", {})]
    for report in (r for r in run["reports"] if r["name"] == "tasks"):
        text = pathlib.Path(report["file"])
        if not text.is_file():
            continue
        over = re.search(r"Not under 1 minute at work: (\d+) of", text.read_text())
        without += not over
        told += bool(over)
        answered = any(a.startswith("WRONG") or re.search(r"\b(S|T)\d+", a) for a in said)
        passed += bool(over and int(over[1]) and not answered)
print("runs that passed one over:", passed)
print("texts without the part:", without)
print("texts with the part:", told)
