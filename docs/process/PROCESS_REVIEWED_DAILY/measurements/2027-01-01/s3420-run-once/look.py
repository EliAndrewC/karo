#!/usr/bin/env python3
# How many `run` lines the event logs hold beyond one for each make, which `make step-times` must count once, and how many runs its kept days tell beyond the makes.
# look.py [since, UTC]: run in the repository; the whole days after that of <since> are read, all kept days from 2026-12-30 on without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import collections, glob, json, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else "2026-12-29"
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
kept = [r for r in map(json.loads, open(common + "/karo-lane/step-times.jsonl")) if r["day"] > since and r["step"].endswith(":run")]
days = {r["day"] for r in kept}
lines, makes = collections.Counter(), collections.defaultdict(set)
for log in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(log, errors="replace"):
        if not line.startswith('{"ev":"Phase"') or '"step":"run"' not in line:
            continue
        try:
            v = json.loads(line)
        except ValueError:
            continue
        if v.get("make") and "run" in v and v["t1"][:10] in days:
            of = (v["t1"][:10], v["make"] + ":run")
            lines[of] += 1
            makes[of].add((v.get("clone"), v["run"]))
over = {(r["day"], r["step"]): r["runs"] - len(makes[r["day"], r["step"]]) for r in kept if (r["day"], r["step"]) in makes}
print("days read:", len(days))
print("lines beyond one a make:", sum(lines.values()) - sum(map(len, makes.values())))
print("runs told beyond the makes:", sum(n for n in over.values() if n > 0))
