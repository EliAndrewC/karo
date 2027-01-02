"""Counts the runner's builders that passed their bound since a moment with no flag of the watchdog's, and the flags by their marks.

usage: flags.py <since, ISO> [<git common dir>]
UNTOLD: builders started since of tasks at work 5 minutes or more past their kind's bound (long_builder.rs), by their output file's last write, and never flagged.
FALSE: long builders' flags since whose last mark is a false alarm.
TOLD: builders flagged since.
"""
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


def moment(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


since = moment(sys.argv[1])
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked, text=True).strip())
lane = common / "karo-lane"


def rows(name, words):
    with open(lane / name, encoding="utf-8") as f:
        for line in f:
            if any(w in line for w in words) and line.rstrip().endswith("}"):
                yield json.loads(line)


told, marks = set(), {}
for r in rows("watchdog.jsonl", ['"long-builder"', '"flag-mark"']):
    if r["event"] == "flag-mark":
        marks[r["flag"]] = r["mark"]
    elif r["event"] == "wake" and moment(r["utc"]) >= since:
        told |= {f["evidence"]["flag"] for f in r["found"] if f["kind"] == "long-builder"}
untold, ends = [], {}
moves = list(rows("lane.jsonl", ['"run-dispatch"', '"run-ended"']))
for r in moves:
    if r.get("move") == "run-ended":
        ends.setdefault(r["agent_log"], moment(r["utc"]))
for r in moves:
    log = r.get("agent_log", "")
    if r.get("move") != "run-dispatch" or log not in ends:
        continue
    run = Path(log).stem
    begun = datetime.strptime(run[-18:], "%Y-%m-%dT%H%M%SZ").replace(tzinfo=timezone.utc).timestamp()
    out = lane / "agents" / f"{run}.log"
    end = min(ends[log], out.stat().st_mtime) if out.exists() else ends[log]
    bound = 9000 if "KIND=build-half" in (r.get("cmd") or "") else 5400
    if begun >= since and end - begun >= bound + 300 and run not in told:
        untold.append(run)
print(f"UNTOLD {len(untold)}: {' '.join(untold)}")
print(f"FALSE {sum(marks.get(t) == 'false-alarm' for t in told)}")
print(f"TOLD {len(told)}")
