#!/usr/bin/env python3
# The figures of the look at the guards' counted times: how many steps of guards on tool calls had a usual time on the last day kept, and how many
# of their runs were counted. Run from the repository, after `make step-times`, which adds the days that are lacking
import json, subprocess

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
rows = [json.loads(l) for l in open(common + "/karo-lane/step-times.jsonl")]
last = max(r["day"] for r in rows)
calls = [r for r in rows if r["day"] == last and r["step"].startswith("hook:") and "ToolUse" in r["step"]]
print("guard steps on tool calls with a usual time:", sum(r["judged"] >= 5 for r in calls))
print("guard runs on tool calls counted:", sum(r["runs"] for r in calls))
