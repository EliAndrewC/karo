#!/usr/bin/env python3
# Of the daily runs since a time: what share of the small changes whose processor seconds are known have no disk written, how many have the disk and no
# processor seconds, and how many have both. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
at = pathlib.Path(common, "karo-lane/process-review.jsonl")
rows = [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []
lacking = alone = both = 0
for run in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    for report in (r for r in run["reports"] if r["name"] == "tasks"):
        text = pathlib.Path(report["file"])
        if not text.is_file():
            continue
        _, _, table = text.read_text().partition("## What each change of 1 to 10 code lines cost")
        for line in table.splitlines():
            if line.startswith("| ") and not line.startswith(("| task", "| the middle")):
                # the task, its lines, then the costs: the processor is the fifth of them, the disk the seventh
                cells = [c.strip() for c in line.split("|")][1:-1]
                cpu, disk = cells[6] != "unknown", cells[8] != "unknown"
                lacking += cpu and not disk
                alone += disk and not cpu
                both += cpu and disk
print("percent without the disk:", round(100 * lacking / max(lacking + both, 1), 1))
print("the disk and no processor:", alone)
print("rows with both:", both)
