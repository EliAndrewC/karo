# counts builder-confine's refusals outside the tree and the builders started since a time, one over the other (S2985)
# PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted
import glob
import json
import os
import sys
import tarfile
from datetime import datetime

# the day alone where no time is given; the log and a transcript both write UTC, as 2026-12-28T20:28:03
since = sys.argv[1].rstrip("Z")
home = os.path.expanduser("~/.claude/")
after = datetime.fromisoformat(since + "+00:00" if "T" in since else since + "T00:00:00+00:00").timestamp()


def entries():
    for path in glob.glob(home + "guard-log/*.json"):
        try:
            yield open(path, "rb").read()
        except OSError:
            continue  # archived meanwhile
    for path in glob.glob(home + "guard-log/archive/*.tar.gz"):
        if os.path.basename(path)[:10] >= since[:10]:
            with tarfile.open(path) as day:
                for member in day:
                    if member.isfile():
                        yield day.extractfile(member).read()


def refused(text):
    if b'"builder-confine"' not in text or b'"outside-tree"' not in text:
        return False
    try:
        e = json.loads(text)
    except ValueError:
        return False
    ours = (e.get("guard"), e.get("event"), e.get("rule")) == ("builder-confine", "blocked", "outside-tree")
    return ours and e.get("session") != "unknown" and e["utc"] >= since


# A builder: a transcript, a session's or a subagent's, whose first message holds the marker of `make builder-brief` and came since then.
def builder(path):
    try:
        if os.path.getmtime(path) < after:
            return False
        lines = open(path, errors="replace").read(200_000).split("\n")
    except OSError:
        return False
    for line in lines:
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("type") == "user":
            said = row["message"]["content"]
            if not isinstance(said, str):
                said = "\n".join(p.get("text", "") for p in said if isinstance(p, dict))
            marked = any(s.startswith("BUILDER-BRIEF ") for s in said.split("\n"))
            return marked and row.get("timestamp", "") >= since
    return False


rows = sum(map(refused, entries()))
paths = glob.glob(home + "projects/*/*.jsonl") + glob.glob(home + "projects/*/*/subagents/agent-*.jsonl")
builders = sum(map(builder, paths))
print(f"refusals {rows}")
print(f"builders started {builders}")
# no builder: nothing to divide, and no miss
print(f"refusals a builder {rows / max(builders, 1):.3f}")
