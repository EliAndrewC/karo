# Counts the builds logged inside the hand-ins (make builder-done) since a time, the share of hand-ins that ended in an error, and the hand-ins.
# Usage: looks.py <start, as 2026-12-31T03:15:00Z> [<end>, else now]
import glob, json, subprocess, sys

start, end = (sys.argv[1:3] + ["9999"])[:2]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
builds, errors, ended = [], 0, 0
for path in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"builder-done"' not in line or '"Phase"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("make") != "builder-done" or d.get("ev") != "Phase" or not start <= d["t"] <= end:
            continue
        if d["step"] in ("build", "tool-build"):
            builds.append("%s %s %s" % (d["t"], d.get("src"), d.get("task")))
        elif d["step"] == "end" and d.get("src") == "hand-in":
            ended += 1
            errors += d.get("code") not in (0, 2)
print("builds inside a hand-in: %d%s" % (len(builds), "".join("\n  " + b for b in sorted(builds))))
print("hand-ins of a hundred ended in an error: %.1f" % (100 * errors / max(ended, 1)))
print("hand-ins: %d" % ended)
