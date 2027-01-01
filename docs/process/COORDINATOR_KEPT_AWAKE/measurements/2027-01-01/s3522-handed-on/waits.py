"""How long the four desk helpers that passed their bound on 2027-01-01 waited for commands that took over 45 s, overlaps counted once.

usage: waits.py [<folder of the coordinator tree's transcripts>]
"""
import json
import sys
from datetime import datetime
from pathlib import Path

LONG_S = 45
RUNS = ["2b1e4fc5", "5d122207", "904d1a38", "49d60ddc"]
home = Path.home() / ".claude/projects/-karo--worktrees-coordinator"
folder = Path(sys.argv[1]) if len(sys.argv) > 1 else home


def at(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


for run in RUNS:
    sent, spans, times = {}, [], []
    for line in next(folder.glob(run + "*.jsonl")).open(encoding="utf-8"):
        r = json.loads(line)
        if "timestamp" not in r:
            continue
        t = at(r["timestamp"])
        times.append(t)
        content = (r.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use":
                sent[b["id"]] = t
            elif b.get("type") == "tool_result" and b["tool_use_id"] in sent:
                spans.append((sent[b["tool_use_id"]], t))
    waited, end = 0, 0
    for a, b in sorted(s for s in spans if s[1] - s[0] > LONG_S):
        waited += max(0, b - max(a, end))
        end = max(end, b)
    print(f"{run} ran {(times[-1] - times[0]) / 60:.0f} min, {waited / 60:.0f} of them in calls over {LONG_S} s")
