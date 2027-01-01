# Counts, since ARGS={start}, the crates that a task's checks compiled after a coverage run of the task had taken them, by folder.
import json, sys, datetime, pathlib, subprocess, collections

CHECKS = ("builder-checks", "crate-checks")
since = sys.argv[1] if len(sys.argv) > 1 else "0"
when = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
since = float(since) if since.replace(".", "").isdigit() else when(since)
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
events = pathlib.Path(common, "karo-events")
log = events / "cover-runs.jsonl"
runs = [json.loads(line) for line in (log.read_text().splitlines() if log.exists() else [])]
runs = [r for r in runs if not r["refused"]]
plain, slow, served = collections.Counter(), 0, 0
for path in sorted(events.glob("*.jsonl")):
    if path == log or path.stat().st_mtime < since:
        continue
    for line in path.open(errors="replace"):
        if '"step":"build"' not in line and '"step":"cover-build"' not in line:
            continue
        row = json.loads(line)
        began = when(row["t0"])
        if began < since or row.get("make") not in CHECKS:
            continue
        # a task's runs are those of its tree whose task is the row's own
        took = lambda r: r["tree"] == row["clone"] and r["at"] < began and r["task"].split(" ")[-1] == row.get("task")
        if not set(row["crates"]) <= {c for r in runs if took(r) for c in r["crates"]}:
            continue
        if row["step"] == "build":
            plain[(row["clone"], row["task"])] += row.get("compiled", 0)
        elif row["make"] == "builder-checks":
            served += 1
            slow = max(slow, when(row["t1"]) - began)
print(f"most crates a task's checks compiled a second time: {max(plain.values(), default=0)}")
print(f"longest coverage build of a task's checks, seconds: {slow:.0f}")
print(f"checks that built in the coverage folder: {served}")
