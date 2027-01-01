# Counts, from the Phase lines since a time, validation's lints of 24 crates or more: how many ran passes side by side, the middle of
# their walls, and the crate lines that ended other than clean or red. Words: the time, as 2027-01-01T00:00 (UTC).
import collections, datetime, glob, json, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
stamp = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
runs = collections.defaultdict(list)
for path in glob.glob(git + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"Phase"' not in line or '"lint"' not in line or '"static"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("step") == "lint" and row.get("make") == "static" and row.get("t0", "") >= since and "run" in row:
            runs[row["clone"], row["run"]].append((stamp(row["t0"]), stamp(row["t1"]), row["code"]))
walls, side, broke = [], 0, 0
for rows in runs.values():
    if len(rows) < 24:
        continue
    rows.sort()
    walls.append(max(r[1] for r in rows) - rows[0][0])
    side += any(b[0] < a[1] for a, b in zip(rows, rows[1:]))
    broke += sum(r[2] not in (0, 101) for r in rows)
walls.sort()
print(f"large lints side by side: {side}")
if walls:
    print(f"middle wall of a large lint: {walls[len(walls) // 2]:.0f} s")
print(f"crate lints ended neither clean nor red: {broke}")
