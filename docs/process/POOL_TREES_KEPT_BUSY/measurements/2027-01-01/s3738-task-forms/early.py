# Counts the standalone tasks briefed since <start> before the time their own file's (waits: <time>) clause names, those briefed
# before the time a report's hold names (an edit of the task may rightly end one, so they are listed, not judged), the builders' reports
# that tell of a task file refused for its form, and the commits of staging that changed an open task's file: python3 early.py <start, UTC>
import glob
import json
import os
import re
import subprocess
import sys
from datetime import datetime

START = sys.argv[1]
# the clause ending a title or description, whatever marks stand round the value
CLAUSE = re.compile(r"^(?:title|description): .*\(waits: (\d{4}-\d\d-\d\dT\d\d:\d\d)(?::\d\d)?Z\)\W*$", re.M)
HOME = "specs/open/standalone-tasks"


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, errors="replace").stdout


common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
# the tasks that name a time, now or once closed: the others' briefs ask git nothing
timed = git("grep", "-l", "-E", r"^(title|description): .*\(waits: [0-9]{4}-", "staging", "--", "specs/")
timed = {os.path.basename(p)[:-3] for p in timed.split()}
holds = {}
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if '"run-early"' in line:
            row = json.loads(line)
            holds.setdefault(row["task"].split()[-1], []).append((row["utc"], row.get("until", "")))
early, lapsed = [], []
with open(f"{common}/builder-pool.log", errors="replace") as log:
    for line in log:
        if '"brief"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:  # a line two writers wrote into at once
            continue
        if row.get("event") != "brief" or row["utc"] < START:
            continue
        for task in re.findall(r"\bS\d+\b", row.get("detail", "")):
            held = [until for at, until in holds.get(task, []) if at < row["utc"]]
            if held and held[-1] > row["utc"]:
                lapsed.append(f"{task} at {row['utc']}, held until {held[-1]}")
            if task not in timed:
                continue
            rev = git("rev-list", "-1", "--first-parent", f"--before={row['utc']}", "staging").strip()
            times = CLAUSE.findall(git("show", f"{rev}:{HOME}/{task}.md"))
            if any(t > row["utc"][:16] for t in times):
                early.append(f"{task} at {row['utc']}, its time {max(times)}Z")
told = 0
since = datetime.fromisoformat(START.replace("Z", "+00:00")).timestamp()
for path in glob.glob(f"{common}/karo-reports/*.md"):
    if os.path.getmtime(path) < since:
        continue
    with open(path, errors="replace") as report:
        text = report.read()
    told += "would read a task's file wrongly" in text
judged = git("log", "--no-merges", f"--since={START}", "--format=%h", "staging", "--", "specs/open/*.md").split()
for e in early:
    print("  " + e)
for e in lapsed:
    print("  hold ended by a change of its task, or by hand: " + e)
print(f"tasks briefed before their time: {len(early)}")
print(f"reports of a task file refused for its form: {told}")
print(f"commits with an open task's file: {len(judged)}")
