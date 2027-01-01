# Counts the coverage runs logged since ARGS={start}: the most runs of a task, repeats escaped, and runs logged.
import json, sys, datetime, pathlib, subprocess

since = sys.argv[1] if len(sys.argv) > 1 else "0"
if not since.replace(".", "").isdigit():
    since = str(datetime.datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp())
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
log = pathlib.Path(common, "karo-events", "cover-runs.jsonl")
rows = [json.loads(line) for line in (log.read_text().splitlines() if log.exists() else [])]
rows = [r for r in rows if r["at"] >= float(since)]
run = [r for r in rows if r["task"] and not r["refused"]]
tasks = [r["task"] for r in run]
print(f"most coverage runs of a task: {max((tasks.count(t) for t in set(tasks)), default=0)}")
print(f"repeats escaped: {sum(1 for r in rows if r['escaped'])}")
print(f"coverage runs logged: {len(rows)}")
