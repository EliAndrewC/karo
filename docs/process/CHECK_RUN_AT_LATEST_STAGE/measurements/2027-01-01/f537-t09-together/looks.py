# Counts how long promotion's checks take, how many of its runs had their two long checks together, and the suites
# that ran out of time and the crate tests that failed and passed when run again alone, both signs of too little room.
# Usage: looks.py <start, as 2026-12-30T21:00:00Z> [<end>]. Reads the lane's log and its attempts' logs.
import json, os, re, statistics, subprocess, sys

start, end = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "9"
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
runs, logs = [], set()
for line in open(common + "/karo-lane/lane.jsonl"):
    if '"run"' not in line or '"checks"' not in line:
        continue
    d = json.loads(line)
    if d["event"] != "run" or d.get("tier") != "check" or "prefix" in d or not start <= d["utc"] < end:
        continue
    by = {c["target"].split()[0]: c for c in d["checks"]}
    rust, hooks = by.get("rust-changed"), by.get("hooks-changed")
    if not rust or not hooks:
        continue
    runs.append((d["minutes"], rust["minutes"], hooks["minutes"], "together" in rust))
    logs.add(d["attempt"])
late, alone = [], []
for log in sorted(logs):
    if not os.path.exists(log):
        continue
    text, name = open(log, errors="replace").read(), os.path.basename(log)
    late += [(name, s) for s in re.findall(r"^\s*TIMEOUT: (\S+) timed out", text, re.M)]
    for row in re.findall(r"^rust-checks: AGAIN (\{.*\})$", text, re.M):
        alone += [(name, t) for t in json.loads(row).get("passed", [])]
for x in late:
    print("timed out:", *x)
for x in alone:
    print("passed alone:", *x)
total = sum(r[0] for r in runs)
print("runs:", len(runs), "minutes:", round(total, 1), "tests:", round(sum(r[1] for r in runs), 1), "suites:", round(sum(r[2] for r in runs), 1))
print("longer of the two, summed:", round(sum(max(r[1], r[2]) for r in runs), 1))
print("median minutes of a run:", round(statistics.median(r[0] for r in runs), 2) if runs else 0)
print("mean minutes of a run:", round(total / len(runs), 2) if runs else 0)
print("suites out of time in 100 runs:", round(100 * len(late) / len(runs), 1) if runs else 0)
print("crate tests passed alone in 100 runs:", round(100 * len(alone) / len(runs), 1) if runs else 0)
print("failed for room in 100 runs:", round(100 * (len(late) + len(alone)) / len(runs), 1) if runs else 0)
print("share of runs together:", round(100 * sum(r[3] for r in runs) / len(runs)) if runs else 0)
