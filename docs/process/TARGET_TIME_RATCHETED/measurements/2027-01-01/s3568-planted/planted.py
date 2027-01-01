#!/usr/bin/env python3
# Of the looks kept since <start>, sums the runs over planted faults that make pace told, and names the tasks.
# planted.py <start, ISO UTC> [<until>], from a clone.
import json, os, subprocess, sys

start, until = sys.argv[1], (sys.argv[2:] or ["9"])[0]
common = os.path.abspath(subprocess.run(["git", "rev-parse", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
total = 0
for line in open(common + "/karo-lane/pace.jsonl"):
    row = json.loads(line)
    if "tasks" in row and start <= row["utc"] < until:
        for t in row["tasks"]:
            n = t["figures"].get("planted-runs", 0)
            if n:
                print(f"{t['task']}: {n:.0f} runs over planted faults")
            total += n
print(f"TOLD {total:.0f}")
