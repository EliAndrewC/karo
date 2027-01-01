# Counts, from the Phase lines since a time, the lint fixes that made a joined call, those whose joined call ended red, and their
# seconds a crate. A run cut short (exit 143) is left out. Words: the time, as 2026-12-31T00:00 (UTC).
import collections, datetime, glob, json, os, statistics, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
runs = collections.defaultdict(list)
for path in glob.glob(git + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"lint-joined"' not in line and '"lint-fix"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("ev") == "Phase" and row.get("step") in ("lint-joined", "lint-fix") and row.get("t0", "") >= since and "run" in row:
            runs[row["clone"], row["run"]].append(row)
stamp = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
joined, red, each = 0, 0, []
for rows in runs.values():
    calls = [r for r in rows if r["step"] == "lint-joined"]
    turns = [r for r in rows if r["step"] == "lint-fix"]
    if not calls or any(r.get("code") == 143 or r.get("cut") for r in rows):
        continue
    joined += 1
    red += any(r["code"] for r in calls)
    if turns:
        each.append((max(stamp(r["t1"]) for r in rows) - min(stamp(r["t0"]) for r in rows)) / len(turns))
print(f"lint fixes with a joined call: {joined}")
print(f"joined calls ended red: {red}")
print(f"median seconds a crate: {statistics.median(each) if each else 0:.1f}")
