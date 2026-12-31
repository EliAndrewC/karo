# Counts, from the Phase lines since a time, the coverage builds made a crate at a time after a red joined one, and what each crate's
# own test build compiled again after a green joined one. Words: the time, as 2026-12-31T00:00 (UTC).
import collections, glob, json, os, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
runs = collections.defaultdict(dict)
for path in glob.glob(git + "/karo-events/*.jsonl"):
    # no file last written before the time holds a line since it
    day = __import__("datetime").datetime.fromtimestamp(os.path.getmtime(path), __import__("datetime").timezone.utc)
    if day.strftime("%Y-%m-%dT%H:%M") < since:
        continue
    for line in open(path, errors="replace"):
        if '"Phase"' not in line or '"build"' not in line and '"cover-build"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("ev") == "Phase" and row.get("step") in ("build", "cover-build") and row.get("t0", "") >= since and "run" in row:
            runs[row["clone"], row["run"], row["step"]][row["t0"]] = row
reds = lone = greens = again = 0
seconds = 0.0
stamp = lambda t: __import__("datetime").datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
for (_, _, step), rows in runs.items():
    red = green = None
    for row in (rows[t] for t in sorted(rows)):
        crates = row.get("crates") or []
        if len(crates) > 1:
            # the second line of a red group, of the build that went on, may name several crates too
            if step == "cover-build" and row["code"] and red is None:
                red, reds = 0, reds + 1
            green = crates if step == "build" and row["code"] == 0 else None
            greens += green is not None
        elif step == "cover-build" and red is not None:
            red += 1
            # the first after the group may be the build that went on
            if red > 1:
                lone += 1
                seconds += stamp(row["t1"]) - stamp(row["t0"])
        elif green and crates and crates[0] in green and row.get("compiled"):
            again += 1
print(f"red joined coverage builds: {reds}")
print(f"crates built alone after one: {lone}, {seconds:.0f} s")
print(f"green joined test builds: {greens}")
print(f"crates compiled again after one: {again}")
