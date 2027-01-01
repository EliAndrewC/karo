#!/usr/bin/env python3
# Counts the promotions since argv[1] (UTC) red by a scan builders now run, and the builders' runs of it with their middle time. S3498.
import calendar
import glob
import json
import os
import re
import statistics
import subprocess
import sys
import time

START = sys.argv[1]
SINCE = calendar.timegm(time.strptime(START[:19].rstrip("Z"), "%Y-%m-%dT%H:%M:%S" if len(START.rstrip("Z")) > 16 else "%Y-%m-%dT%H:%M"))
GIT = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()

scans = others = 0
for path in sorted(glob.glob(f"{GIT}/karo-lane/attempts/check-*.log")):
    if os.path.getmtime(path) < SINCE or not re.fullmatch(r"check-\d+\.log", os.path.basename(path)):
        continue
    with open(path, errors="replace") as f:
        red = " ".join(re.findall(r"^\S*hooks-test FAILED:([^\x1b\n]*)", f.read(), re.M)).split()
    if {"pipe-race", "suite-on-no-roster"} & set(red):
        scans += 1
        print(f"{os.path.basename(path)}: {' '.join(red)}")
    if {"check-tool-signals", "rust-tooling"} & set(red):
        others += 1
took, refused = [], 0
for path in glob.glob(f"{GIT}/karo-events/*.jsonl"):
    with open(path, errors="replace") as f:
        for raw in f:
            if '"step":"check:pipe-race"' not in raw or '"make":"builder-checks"' not in raw:
                continue
            x = json.loads(raw)
            if calendar.timegm(time.strptime(x["t0"][:19], "%Y-%m-%dT%H:%M:%S")) < SINCE:
                continue
            ends = [calendar.timegm(time.strptime(x[k][:19], "%Y-%m-%dT%H:%M:%S")) + float("0" + x[k][19:].rstrip("Z")) for k in ("t0", "t1")]
            took.append(ends[1] - ends[0])
            refused += x.get("code") == 1
print(f"promotions red by pipe-race or a suite on no roster: {scans}")
print(f"promotions red by the two scans builders do not run: {others}")
print(f"builders' runs of pipe-race: {len(took)}")
print(f"of them refused: {refused}")
print(f"middle seconds of pipe-race in builder-checks: {statistics.median(took) if took else 0:.2f}")
