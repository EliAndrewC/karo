"""Counts the spec and plan amendments that the desk sent up to the session, and those the lane's runner did, since a moment.

usage: count.py <since, ISO> [<git common dir>]
UP: SESSION: lines of the desk's reports that ask for a spec or plan amendment (its own words: spec-cycle, or amend with spec or plan).
LINES: every SESSION: line, for the eye.
UNTOLD: cycles ended 50 minutes ago or more whose end no helper's asks and no wake holds.
RUN: cycles that `make spec-cycle` had the runner start.
"""
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

OVER_S = 50 * 60


def moment(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


since = moment(sys.argv[1])
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked, text=True).strip())


def rows(name):
    with open(common / "karo-lane" / name, encoding="utf-8") as f:
        for line in f:
            if line.startswith("{") and line.rstrip().endswith("}"):
                r = json.loads(line)
                if "utc" in r and moment(r["utc"]) >= since:
                    yield r


sent, heard = [], []
for r in rows("watchdog.jsonl"):
    if r.get("event") == "desk":
        heard.append(r["asks"])
        found = re.findall(r"^\W*SESSION:.*", r["report"] or "", re.M)
        for x in found:
            # a report can hold its line twice, and two helpers one line: it is one matter
            if x not in [y for _, y in sent]:
                sent.append((r["utc"], x))
    elif r.get("event") == "wake":
        heard += [x.get("line", "") for x in r.get("found", [])]
up = [(u, x) for u, x in sent if re.search(r"spec.cycle|amend\b.{0,60}\b(spec|plan)\b", x, re.I)]
run = [r for r in rows("lane.jsonl") if r.get("move") in ("spec-cycle-started", "spec-cycle-ended")]
now = datetime.now().timestamp()
ended = [r for r in run if r["move"] == "spec-cycle-ended" and now - moment(r["utc"]) >= OVER_S]
untold = [r for r in ended if not any(r["said"] in h for h in heard)]
print(f"UP {len(up)}: {' '.join(u for u, _ in up)}")
print(f"LINES {len(sent)}")
print(f"UNTOLD {len(untold)} of {len(ended)} ended")
print(f"RUN {sum(r['move'] == 'spec-cycle-started' for r in run)}")
