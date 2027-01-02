# Counts the builders started on an API key, those of them on a research task, and the starts that the runner refused or made since a time.
# Usage: keyed.py <since, UTC> [<another clone whose task files to read> ...]
import glob
import json
import re
import subprocess
import sys


def git(*words):
    return subprocess.run(["git", "rev-parse", *words], capture_output=True, text=True, check=True).stdout.strip()


since = sys.argv[1]
lane = git("--path-format=absolute", "--git-common-dir") + "/karo-lane"
research, known = set(), set()
for clone in [git("--show-toplevel"), *sys.argv[2:]]:
    for path in glob.glob(clone + "/specs/**/*.md", recursive=True):
        name = re.search(r"/(?:F(\d+)\.(T\d+)|(S\d+))\.md$", path)
        if not name:
            continue
        task = f"{name[1]}-{name[2]}" if name[1] else f"standalone-{name[3]}"
        known.add(task)
        head = open(path, errors="replace").read().split("\n---", 1)[0]
        if re.search(r"^research:.*\bsources\b|^kind: docs/map", head, re.M) or re.search(r"^title:.*\[kind: docs/map\]", head, re.M):
            research.add(task)
keyed = on_research = unread = 0
for line in open(lane + "/agents/launched.jsonl"):
    row = json.loads(line)
    if row["utc"] < since or "account" not in row or not row["marker"].startswith("run-"):
        continue
    keyed += 1
    task = row["marker"].removeprefix("run-")
    unread += task not in known
    if task in research:
        on_research += 1
        print(f"  {row['utc']} {task} on {row['account']}'s key")
asked = refused = wrong = 0
for line in open(lane + "/lane.jsonl"):
    if '"run-dispatch"' not in line and '"run-refused"' not in line:
        continue
    row = json.loads(line)
    if row["utc"] < since:
        continue
    asked += 1
    if "is research, which never runs on an API key" in row.get("said", ""):
        refused += 1
        ids = row["task"].split(" ", 1)
        wrong += not any(f"{ids[0]}-{i}" in research for i in ids[1].split(","))
print(f"on a key {keyed}, {unread} of a task whose file was not found")
print(f"refused as research {refused}")
print(f"research on a key {on_research}")
print(f"refused though no research {wrong}")
print(f"starts asked {asked}")
