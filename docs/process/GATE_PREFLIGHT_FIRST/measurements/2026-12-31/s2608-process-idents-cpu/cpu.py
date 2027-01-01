"""Counts what `check process-idents` costs a builder's run since a time: its median processor seconds over those of md-size, a step
nobody changed, read from the same runs, so that a slower machine moves both.

    python3 -I cpu.py <from UTC>
"""
import glob, json, os, subprocess, sys
from datetime import datetime
from statistics import median


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


lo = at(sys.argv[1])
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
took = {"check:process-idents": {}, "check:md-size": {}}
for path in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"make":"builder-checks"' in line and '"cpu"' in line and '"Phase"' in line:
            row = json.loads(line)
            if row["step"] in took and at(row["t0"]) >= lo:
                took[row["step"]][row["clone"], row["run"]] = row["cpu"]
ours, other = took.values()
both = ours.keys() & other.keys()
if both:
    mine, theirs = median(ours[k] for k in both), median(other[k] for k in both)
    print(f"process-idents {mine:.2f} processor seconds, md-size {theirs:.2f}, over {len(both)} runs")
    print(f"times md-size {mine / max(theirs, 0.01):.1f}")
print(f"runs {len(both)}")
