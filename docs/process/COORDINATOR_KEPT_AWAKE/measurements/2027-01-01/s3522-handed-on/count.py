"""Counts the asks that the session's desk gave back unfinished, or handed to a next helper, since a moment.

usage: count.py <since, ISO> [<git common dir>]
BACK: helpers that ended with no report and whose asks woke the session.
LOST: asks handed on 50 minutes ago or more that no later helper's end and no wake holds.
HANDED: helpers whose asks went on to a next one.
"""
import json
import subprocess
import sys
from datetime import datetime
from pathlib import Path

OVER_S = 50 * 60

since = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked, text=True).strip())
ends, wakes = [], []
with open(common / "karo-lane" / "watchdog.jsonl", encoding="utf-8") as f:
    for line in f:
        if not (line.startswith("{") and line.rstrip().endswith("}")):
            continue
        r = json.loads(line)
        if r.get("t", 0) < since:
            continue
        if r.get("event") == "desk":
            ends.append(r)
        elif r.get("event") == "wake" and not r.get("desk"):
            wakes += [(r["t"], x.get("line", "")) for x in r.get("found", [])]
silent = [r for r in ends if not r["report"]]
handed = [r for r in silent if r.get("handed")]
back = [r for r in silent if not r.get("handed")]


def went_on(h):
    later = any(r["t"] > h["t"] and r["asks"] == h["asks"] for r in ends)
    return later or any(t > h["t"] and h["asks"] in line for t, line in wakes)


now = datetime.now().timestamp()
old = [h for h in handed if now - h["t"] >= OVER_S]
print(f"BACK {len(back)} of {len(ends)} helpers: {' '.join(r['utc'] for r in back)}")
print(f"LOST {sum(not went_on(h) for h in old)} of {len(old)} handed on")
print(f"HANDED {len(handed)}")
