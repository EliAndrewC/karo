# Counts, since ARGS={start}, the crates that `make rust-test ONLY=` compiled in the ordinary folder after a coverage run had taken its crate.
import json, sys, datetime, pathlib, subprocess, collections

since = sys.argv[1] if len(sys.argv) > 1 else "0"
when = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
since = float(since) if since.replace(".", "").isdigit() else when(since)
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
events = pathlib.Path(common, "karo-events")
log = events / "cover-runs.jsonl"
runs = [json.loads(line) for line in (log.read_text().splitlines() if log.exists() else [])]
twice, served = collections.Counter(), 0
for path in sorted(events.glob("*.jsonl")):
    if path == log or path.stat().st_mtime < since:
        continue
    for line in path.open(errors="replace"):
        if '"make":"rust-test"' not in line or '"step":"build"' not in line and '"step":"cover-build"' not in line:
            continue
        row = json.loads(line)
        began = when(row["t0"])
        if began < since:
            continue
        if row["step"] == "cover-build":
            served += 1
            continue
        # a task's runs are those of its tree whose task is the row's own
        took = lambda r: r["tree"] == row["clone"] and not r["refused"] and r["at"] < began and r["task"].split(" ")[-1] == row.get("task")
        covered = {c for r in runs if took(r) for c in r["crates"]}
        if set(row["crates"]) <= covered:
            twice[(row["clone"], row["task"])] += row.get("compiled", 0)
print(f"most crates a task compiled a second time: {max(twice.values(), default=0)}")
print(f"named tests built in the coverage folder: {served}")
