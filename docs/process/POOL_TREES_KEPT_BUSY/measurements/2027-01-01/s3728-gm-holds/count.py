# Counts, since a time, how holds that wait for the GM fared: lifted by a program, priority lifts, and holds that stand.
import json, subprocess, sys

start = sys.argv[1] if len(sys.argv) > 1 else ""
common = subprocess.check_output(["git", "rev-parse", "--git-common-dir"], text=True).strip()
held = json.load(open(f"{common}/pool-hold.json")).get("tasks", [])
gm = {h["name"] for h in held if any(w == "GM" or w.startswith("GM:") for w in h.get("on", []))}
lifted = []
for line in open(f"{common}/builder-pool.log", errors="replace"):
    if '"hold-lifted"' in line:
        row = json.loads(line)
        if row.get("utc", "") >= start:
            lifted.append(row)
programs = [r for r in lifted if not r.get("by", "").startswith("make pool-hold")]
print("waiting holds a program lifted:", sum(n in gm for r in programs for n in r["names"]))
print("holds the priority lifted:", sum(len(r["names"]) for r in lifted if r.get("by") == "make prioritize"))
print("holds recorded as waiting for the GM:", len(gm))
