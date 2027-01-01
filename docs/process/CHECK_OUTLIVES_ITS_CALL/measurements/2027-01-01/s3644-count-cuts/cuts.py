"""Counts the runs of `make split-count`, `task-time` and `task-add` in builders' trees since a time, and those ended with code 143.

    python3 -I cuts.py <from UTC>

From the event log's phase lines: a run is its `make` and `run`, and one is ended where a line of it has code 143.
"""
import glob, json, re, subprocess, sys

lo = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
runs = {}
for path in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"Phase"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("make") not in ("split-count", "task-time", "task-add") or row.get("t", "") < lo:
            continue
        if not re.search(r"\.worktrees/b\d", row.get("clone") or ""):
            continue
        key = (row["make"], row.get("run"))
        runs[key] = runs.get(key, False) or row.get("code") == 143
print("runs", len(runs))
print("ended with 143", sum(runs.values()))
print("filings ended with 143", sum(cut for (make, _), cut in runs.items() if make == "task-add"))
