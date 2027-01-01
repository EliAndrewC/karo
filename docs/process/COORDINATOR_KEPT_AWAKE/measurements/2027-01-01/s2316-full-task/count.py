# Counts, since a time, the runner's filings left unfiled on staging (UNFILED) and the task files of the runner's holding one note twice (TWICE).
import collections, glob, json, subprocess, sys
from datetime import datetime

git = lambda *a: subprocess.check_output(["git", *a], text=True).strip()
common, top = git("rev-parse", "--git-common-dir"), git("rev-parse", "--show-toplevel")
since = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
unfiled = 0
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for text in log:
        try:
            row = json.loads(text)
        except ValueError:
            continue
        said = str(row.get("line", ""))
        if row.get("event") == "owed" and "NOT filed onto staging" in said and float(row.get("at") or 0) >= since:
            unfiled += 1


def added(path, note):
    at = 0.0
    for line in git("blame", "--line-porcelain", "--", path).splitlines():
        if line.startswith("committer-time "):
            at = float(line.split()[1])
        elif line == "\t" + note:
            yield at


twice = 0
for path in glob.glob(f"{top}/specs/*/standalone-tasks/S*.md"):
    with open(path, errors="replace") as task:
        lines = task.read().splitlines()
    if not any(l.startswith(("watch: ", "again: ")) for l in lines):
        continue
    notes = collections.Counter(l for l in lines if l.startswith("      folded in: "))
    for note, n in notes.items():
        if n > 1 and any(at >= since for at in added(path, note)):
            twice += 1
print(f"UNFILED {unfiled}\nTWICE {twice}")
