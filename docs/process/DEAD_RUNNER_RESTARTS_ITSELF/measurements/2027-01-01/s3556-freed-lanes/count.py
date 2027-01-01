# Counts what came of the lanes that a move of karo's running build asked to start again (S3556), from the log those starts write.
# usage: count.py [start, as 2027-01-01T00:00:00Z]. FAILED: starts that ended in no runner. USED: runners started or parked batches taken up,
# and 1 where no lane of a served project was stopped on a refusal since the start, so that there was nothing to start.
import json, os, pathlib, subprocess, sys, tomllib

start = sys.argv[1] if len(sys.argv) > 1 else ""
root = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
listed = tomllib.loads(pathlib.Path(root, ".settings/project/projects.toml").read_text())
tools = pathlib.Path(os.environ.get("KARO_TOOLS_DIR") or pathlib.Path.home() / ".cache/l7r-tools")
log = tools / "running-lanes.log"
lines = log.read_text(errors="replace").splitlines() if log.exists() else []
began = sum("the runner started (pid" in x or "the runner already runs (pid" in x for x in lines)
failed = sum("holds no lock after" in x or x.startswith("karo-gate") for x in lines)
refusals = 0
for name, row in listed["projects"].items():
    lane = pathlib.Path(row["path"], ".git/karo-lane/lane.jsonl")
    if name == listed["factory"] or not lane.exists():
        continue
    for text in lane.open():
        x = json.loads(text)
        owed = x.get("event") == "owed" and "refused" in x and "answer" not in x
        refusals += x["utc"] >= start and (owed or x.get("event") == "unowned")
print(f"FAILED {failed}, USED {began + (refusals == 0)}; started {began}, refusals {refusals}")
