#!/usr/bin/env python3
# Counts the promotions since argv[1] (UTC) red by tool-signals or rust-tooling, and the builders' runs of the two with their middle time. S3530.
import calendar
import glob
import json
import os
import re
import statistics
import subprocess
import sys
import time

FORM = "%Y-%m-%dT%H:%M:%S"


def at(stamp):
    return calendar.timegm(time.strptime(stamp[:19], FORM))


START = sys.argv[1].rstrip("Z")
SINCE = at(START if len(START) > 16 else START + ":00")
GIT = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()

reds = 0
for path in sorted(glob.glob(f"{GIT}/karo-lane/attempts/check-*.log")):
    if os.path.getmtime(path) < SINCE or not re.fullmatch(r"check-\d+\.log", os.path.basename(path)):
        continue
    with open(path, errors="replace") as f:
        red = " ".join(re.findall(r"^\S*hooks-test FAILED:([^\x1b\n]*)", f.read(), re.M)).split()
    if {"check-tool-signals", "rust-tooling"} & set(red):
        reds += 1
        print(f"{os.path.basename(path)}: {' '.join(red)}")
took = []
for path in glob.glob(f"{GIT}/karo-events/*.jsonl"):
    with open(path, errors="replace") as f:
        for raw in f:
            if '"make":"builder-checks"' not in raw or not re.search(r'"step":"check:(tool-signals|rust-tooling)"', raw):
                continue
            x = json.loads(raw)
            if at(x["t0"]) >= SINCE:
                ends = [at(x[k]) + float("0" + x[k][19:].rstrip("Z")) for k in ("t0", "t1")]
                took.append(ends[1] - ends[0])
print(f"promotions red by tool-signals or rust-tooling: {reds}")
print(f"builders' runs of the two scans: {len(took)}")
print(f"middle seconds of a run in builder-checks: {statistics.median(took) if took else 0:.2f}")
