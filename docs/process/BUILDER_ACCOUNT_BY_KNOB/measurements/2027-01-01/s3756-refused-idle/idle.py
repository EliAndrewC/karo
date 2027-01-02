# Counts the builders resumed after their API key ran out of credit, those left idle for over two minutes first, and those whose session was not taken up.
# Usage: idle.py <since, UTC>
import glob
import json
import os
import subprocess
import sys
from datetime import datetime


def when(text):
    return datetime.fromisoformat(text[:19]).timestamp()


since = when(sys.argv[1])
common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
    capture_output=True, text=True, check=True,
).stdout.strip()
resumed = idle = lost = 0
for line in open(common + "/karo-lane/agents/launched.jsonl"):
    row = json.loads(line)
    if "after_refusal" not in row or when(row["utc"]) < since:
        continue
    resumed += 1
    try:
        lost += open(row["agent_log"] + ".err").read().startswith("Failed to resume session")
    except OSError:
        pass
    # the first refusal of the unbroken row of them that this resume follows, no turn of the model's between
    first = when(row["after_refusal"])
    folder = os.path.expanduser("~/.claude/projects/") + row["tree"].replace("/", "-").replace(".", "-")
    for path in glob.glob(f"{folder}/{row['session']}.jsonl"):
        run = None
        for text in open(path):
            try:
                turn = json.loads(text)
            except ValueError:
                continue
            if turn.get("type") != "assistant" or turn.get("isSidechain"):
                continue
            if turn["timestamp"] > row["after_refusal"]:
                break
            if turn.get("error") == "billing_error":
                run = run or turn["timestamp"]
            else:
                run = None
        first = when(run) if run else first
    waited = when(row["utc"]) - first
    idle += waited > 120
    print(f"  {row['utc']} {row['marker']} resumed {waited:.0f} s after its refusal")
print(f"idle over two minutes {idle}")
print(f"session not taken up {lost}")
print(f"resumed {resumed}")
