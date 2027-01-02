# Counts, since <start>, the builders that ended on an ask for a suite's estimate an earlier builder of the task had made, the holds for an estimate
# a day old with no builder since, the holds made, and over every report kept those that ask while stopped: python3 look.py <start, UTC>
import collections
import glob
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone


def epoch(stamp):
    return datetime.fromisoformat(stamp.replace("Z", "+00:00")).timestamp()


START = epoch(sys.argv[1])
ASK = re.compile(r"make expected-suites SUITE=(\"[^\"<]+\"|[\w.-]+)")


# The suites the report `text` asks for, in its STATE or its FOR THE SESSION field's asking items, and whether its builder ended with nothing left to wait for.
def read(text):
    state = re.search(r"^STATE:.*", text, re.M)
    session = re.search(r"^FOR THE SESSION:(.*?)(?=^[A-Z][A-Z -]+:|\Z)", text, re.M | re.S)
    asking = [i for i in re.split(r"\n- |(?=NOTE:)", session[1] if session else "") if not i.strip().startswith("NOTE:")]
    said = " ".join([state[0] if state else "", *asking])
    return sorted({m[1].strip('"').rstrip(".") for m in ASK.finditer(said)}), not (state and re.search("(?i)not met|stopped before building", state[0]))


git = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(git, capture_output=True, text=True, check=True).stdout.strip()
asked, reports, unmet, sound = collections.defaultdict(list), 0, 0, 0
for path in glob.glob(f"{common}/karo-reports/*.md"):
    with open(path, errors="replace") as report:
        suites, handed = read(report.read())
    reports += 1
    unmet += bool(suites) and not handed
    sound += bool(suites) and handed
    if suites and not handed:
        task = re.sub(r"(-ended-\d+)?\.md$", "", os.path.basename(path))
        asked[task, tuple(suites)].append(os.path.getmtime(path))
again = sum(sum(t >= START for t in sorted(times)[1:]) for times in asked.values())
holds, started = [], collections.defaultdict(list)
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if '"run-early"' in line and '"estimate"' in line:
            m = json.loads(line)
            if epoch(m["utc"]) >= START:
                holds.append((m.get("task", ""), epoch(m["utc"])))
        elif '"run-dispatch"' in line:
            m = json.loads(line)
            started[m.get("task", "")].append(epoch(m["utc"]))
day = datetime.now(timezone.utc).timestamp() - 86400
left = sum(at < day and not any(s > at for s in started[task]) for task, at in holds)
print(f"builders ended on an ask made before: {again}")
print(f"holds a day old with no builder since: {left}")
print(f"holds for an estimate: {len(holds)}")
print(f"of {reports} reports, asking while stopped: {unmet}, asking with the work done: {sound}")
