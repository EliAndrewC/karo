# Counts what the watchdog filed of slow hooks since a time, and how many were past a bar under 3 s, each hook's own (S3470). Writes nothing.
import calendar, json, re, subprocess, sys, time
start = calendar.timegm(time.strptime(sys.argv[1][:19], "%Y-%m-%dT%H:%M:%S"))
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
filed = 0
for line in open(git + "/karo-lane/watchdog.jsonl"):
    if '"slow-hook"' not in line: continue
    row = json.loads(line)
    if row["t"] >= start: filed += sum(len(f["evidence"]["causes"]) for f in row["found"] if f["kind"] == "slow-hook")
kept = json.load(open(git + "/karo-lane/slow-hooks.json"))["causes"].values()
own = sum(1 for c in kept if c.get("bar", 3) < 3)
days = max((time.time() - start) / 86400, 1)
print(f"causes of the last day past a bar of their own: {own}")
print(f"slow hooks filed a day: {filed / days:.1f}")
