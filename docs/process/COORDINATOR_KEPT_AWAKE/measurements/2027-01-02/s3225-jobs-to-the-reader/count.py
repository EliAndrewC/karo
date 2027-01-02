"""Counts the asks that the desk's reader was given since a moment, and those of them that were no judgment of the desk.

usage: count.py <since, ISO> [<git common dir>]
READER: helpers of the kind desk-read that ended.
JOBS: those of them whose report says that the ask was no judgment of the desk.
SENT UP: reports of the other helpers with a SESSION: line that hands on a judgment of the desk.
NAMED: owed items naming the desk that went to the helper that does jobs.
"""
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path


def moment(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


since = moment(sys.argv[1])
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked, text=True).strip())

reader, other = [], []
with open(common / "karo-lane" / "watchdog.jsonl", encoding="utf-8") as f:
    for line in f:
        if line.startswith("{") and line.rstrip().endswith("}"):
            r = json.loads(line)
            if r.get("event") == "desk" and moment(r["utc"]) >= since:
                (reader if "desk-read" in Path(r.get("log") or "").name else other).append(r)
NO = r"\b(no|not a|not any|isn't a) judge?ment\b"
jobs = [r for r in reader if re.search(NO, r["report"] or "", re.I)]
UP = r"^\W*SESSION:.*\b(judges the desk|judge?ment of the desk|judge the desk)\b"
up = [r for r in other if re.search(UP, r["report"] or "", re.M | re.I)]
OWED = r"^(owed: #|watchdog: owed item due).*(?<![\w/.-])desk(?![\w/-])"
named = [x for r in other for x in r["asks"].splitlines() if re.search(OWED, x, re.I)]
print(f"READER {len(reader)}: {' '.join(r['utc'] for r in reader)}")
print(f"JOBS {len(jobs)}: {' '.join(r['utc'] for r in jobs)}")
print(f"SENT UP {len(up)}: {' '.join(r['utc'] for r in up)}")
print(f"NAMED {len(named)}")
