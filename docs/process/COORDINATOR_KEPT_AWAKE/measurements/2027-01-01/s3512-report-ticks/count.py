"""Counts, since a moment, the ticks that a builder's report asked of the runner for tasks a hand-in holds.

usage: count.py <since, ISO> [<git common dir>]
REFUSED: such ticks the session was told the runner could not make.
A task the hand-in's message leaves open is left out: its tick is still the runner's to make.
ASKED: tasks a report asked the runner to tick that were handed in.
LOST: of ASKED, those no hand-in commit of theirs closed.
"""
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

TICK = re.compile(r"RUNNER: `?make tick F=([\w.-]+) T=([\w.,-]+)")

since = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked_dir = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked_dir, text=True).strip())


def lines(path):
    with open(path, encoding="utf-8") as f:
        for line in f:
            try:
                yield json.loads(line)
            except json.JSONDecodeError:
                continue  # a line half written


def at(line):
    return datetime.fromisoformat(line["utc"].replace("Z", "+00:00")).timestamp()


def pairs(text):
    return [(f, t) for f, ts in TICK.findall(text) for t in ts.split(",")]


def left_open(commit, task):
    shown = ["git", f"--git-dir={common}", "log", "-1", "--format=%B", commit]
    message = subprocess.run(shown, capture_output=True, text=True).stdout
    return re.search(rf"^Leaves open:[^>\n]*\b{task}\b", message, re.M)


commits = {}
for line in lines(common / "builder-pool.log"):
    if line.get("event") == "done" and line.get("handed_in"):
        feature, _, tasks = line["detail"].partition(" ")
        for task in tasks.split(",") + line.get("also", []):
            task = task.split(":")[-1]
            if not left_open(line["commit"], task):
                commits.setdefault((feature, task), []).append(line["commit"])


def closes(commit, task):
    shown = ["git", f"--git-dir={common}", "show", "--format=", "--no-renames", commit, "--", "specs"]
    diff = subprocess.run(shown, capture_output=True, text=True).stdout
    return re.search(rf"^\+- \[x\] {task} |^\+\+\+ b/specs/(?:.*/)?closed/(?:.*/)?(?:F\d+\.)?{task}\.md$", diff, re.M)


refused = set()
for line in lines(common / "karo-lane" / "lane.jsonl"):
    if line.get("event") == "owed" and at(line) >= since:
        for item in line.get("line", "").split(" | "):
            if "(the runner could not:" in item:
                refused.update(p for p in pairs(item) if p in commits)

asked = set()
for report in (common / "karo-reports").glob("*.md"):
    if report.stat().st_mtime >= since:
        asked.update(p for p in pairs(report.read_text(encoding="utf-8")) if p in commits)

lost = [p for p in asked if not any(closes(c, p[1]) for c in commits[p])]
print(f"REFUSED {len(refused)}")
print(f"ASKED {len(asked)}")
print(f"LOST {len(lost)}")
