#!/usr/bin/env python3
# What promotions cut short since argv[1] (UTC) lost of their hook suites: the jobs they passed that the next ran again over the same code. S3465.
import glob
import json
import os
import re
import subprocess
import sys

START = sys.argv[1]
GIT = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()


def lines(path, *words):
    with open(path, "rb") as f:
        for raw in f:
            if all(w in raw for w in words):
                try:
                    yield json.loads(raw)
                except ValueError:
                    pass


def same_code(a, b):
    got = subprocess.run(["git", "--git-dir", GIT, "diff", "--name-only", a, b], capture_output=True, text=True)
    return got.returncode == 0 and all(p.startswith("specs/") for p in got.stdout.split())


lane = [x for x in lines(f"{GIT}/karo-lane/lane.jsonl", b'"tier":"check"') if x.get("utc", "") >= START]
taken = [x for x in lane if x["event"] == "snapshot"]
ended = {x.get("id") for x in lane if x["event"] == "run"}
runs = {}
for path in glob.glob(f"{GIT}/karo-events/*.jsonl"):
    for x in lines(path, b'"src":"hooks"', b'"step":"suite"', b'/.worktrees/check"'):
        if x.get("make") == "check-tier" and x["t0"] >= START and x.get("code") == 0:
            runs[(x["name"], x["t0"])] = x
cut = again = 0
for i, (a, b) in enumerate(zip(taken, taken[1:])):
    if a["id"] in ended or not same_code(a["snapshot"], b["snapshot"]):
        continue
    cut += 1
    till = taken[i + 2]["utc"] if i + 2 < len(taken) else "9"
    passed = {n for n, t in runs if a["utc"] <= t < b["utc"]}
    once_more = sorted(passed & {n for n, t in runs if b["utc"] <= t < till})
    again += len(once_more)
    print(f"{a['id']} then {b['id']}: {len(passed)} jobs passed, {len(once_more)} run again: {' '.join(once_more)}")
stood = broke = 0
for path in glob.glob(f"{GIT}/karo-lane/attempts/check-*.log"):
    if os.path.getmtime(path) < __import__("calendar").timegm(__import__("time").strptime(START[:19], "%Y-%m-%dT%H:%M:%S")):
        continue
    with open(path, errors="replace") as f:
        text = f.read()
    stood += len(re.findall(r"^hooks-test: \S+ not run again: it passed here at ", text, re.M))
    broke += len(re.findall(r"^ *FAIL: (?:other content|another tree|other tools|a job that was red) runs? ", text, re.M))
print(f"promotions cut short, the next over the same code: {cut}")
print(f"passed jobs run again: {again}")
print(f"jobs that stood on a pass: {stood}")
print(f"passes that stood wrongly in the suite's own cases: {broke}")
