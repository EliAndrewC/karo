#!/usr/bin/env python3
# Of the daily runs since a time: how many passed over a validation or practice run that ended in their hours or left a question on it unanswered, and how many
# asked for that report at all. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""


def lines(at):
    return [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []


ends = [r["utc"] for r in lines(pathlib.Path(common, "karo-lane/lane.jsonl")) if r.get("event") == "landed" and "batch" in r]
for run in pathlib.Path(common, "karo-practice-runs").glob("*/steps.jsonl"):
    ends += [max((r["t1"] for r in lines(run) if "t1" in r), default="")]
rows = lines(pathlib.Path(common, "karo-lane/process-review.jsonl"))
passed = silent = asked = 0
for first in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    of = [r for r in rows if r["run"] == first["run"]]
    told = [r for r in first["reports"] if r["name"] == "validation"]
    skipped = any(s.startswith("validation:") for s in first["skipped"])
    asked += bool(told) or skipped
    passed += skipped and any(first["since"] < e <= first["run"] for e in ends)
    if any(r.get("closed") for r in of):
        answers = {k for r in of for k in (r.get("answers") or {})}
        silent += sum(i not in answers for r in told for i in r["ids"])
print("passed over or not answered:", passed + silent)
print("runs that asked for it:", asked)
