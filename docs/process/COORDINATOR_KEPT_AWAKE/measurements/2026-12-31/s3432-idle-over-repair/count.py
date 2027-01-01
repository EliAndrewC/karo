"""Counts the watchdog's lines of promotion idle beside the open repairs of red promotions, since a moment.

usage: count.py <since, ISO> [<git common dir>]
FALSE: lines that call promotion idle while such a repair was open and that do not say nobody works it.
UNSAID: such repairs open 20 minutes or more over which no line, a freeze or a hold on purpose, was said.
HELD: lines that name such a repair as holding promotion on purpose.
"""
import json
import subprocess
import sys
from datetime import datetime
from pathlib import Path

LEAST_S = 20 * 60


def at(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


def rows(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.startswith('{"') and x.rstrip().endswith("}")]


since = at(sys.argv[1])
if len(sys.argv) > 2:
    common = Path(sys.argv[2])
else:
    asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
    common = Path(subprocess.check_output(asked, text=True).strip())
lane = common / "karo-lane"
ends = {}
for l in rows(lane / "lane.jsonl") + rows(common / "builder-pool.log"):
    r = l.get("repair") if l.get("event") == "moved" else None
    if l.get("event") in ("done", "moot"):
        r = l.get("repair_of")
    if r and l.get("utc"):
        ends[r] = min(at(l["utc"]), ends.get(r, float("inf")))
spans = {
    e["repair"]: (at(e["utc"]), ends.get(e["repair"], float("inf")))
    for e in rows(lane / "repairs.jsonl")
    if e.get("why") == "promotion"
}
said = [
    (w["t"], f["line"], f["evidence"].get("on_purpose", False))
    for w in rows(lane / "watchdog.jsonl")
    if w.get("event") == "wake" and w.get("t", 0) >= since
    for f in w.get("found", [])
    if f.get("kind") == "promotion-idle"
]


def over(t):
    return [r for r, (a, b) in spans.items() if a <= t < b]


false = [t for t, line, purpose in said if over(t) and not purpose and "which nobody works" not in line]
held = [t for t, line, purpose in said if purpose and "waits on repair" in line]
now = datetime.now().timestamp()
late = [(r, a, min(b, now)) for r, (a, b) in spans.items() if a >= since and min(b, now) - a >= LEAST_S]
unsaid = [r for r, a, b in late if not any(a <= t < b for t, _, _ in said)]
print(f"FALSE {len(false)} of {len(said)} lines, over {len({r for t in false for r in over(t)})} repairs")
print(f"UNSAID {len(unsaid)} of {len(late)} repairs open 20 minutes or more: {' '.join(unsaid)}")
print(f"HELD {len(held)}")
