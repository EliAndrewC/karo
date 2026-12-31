# The three figures of standalone S3265's looks: python3 validation.py <start, ISO UTC>. Over validation's gate runs since the start: how many
# reds hold a package red by the one form of answer that none of the run's red units names; how many re-checks could not start;
# how many runs held an answer at all. Reads the lane's log and the attempts' files a line at a time, writes nothing.
import datetime
import json
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
COMMON = subprocess.run(["git", "-C", str(HERE), "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
START = datetime.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00"))
RED = re.compile(r"answer: (\S+) (?:failed|broke)\t([^\t\n]+)")
unnamed = unstarted = answered = runs = 0
for line in open(pathlib.Path(COMMON, "karo-lane/lane.jsonl"), errors="replace"):
    if '"run"' not in line and '"recheck"' not in line:
        continue
    row = json.loads(line)
    if row.get("tier") or datetime.datetime.fromisoformat(row["utc"].replace("Z", "+00:00")) < START:
        continue
    if row["event"] == "recheck":
        unstarted += row.get("code") == -1
        continue
    log = pathlib.Path(row.get("attempt") or "")
    if row["event"] != "run" or not log.is_file():
        continue
    runs += 1
    red, said = set(), False
    for text in open(log, errors="replace"):
        said |= text.startswith("answer: ")
        found = RED.match(text)
        if found:
            red.add(found[2])
    answered += said
    units = " ".join(row.get("red") or [])
    unnamed += bool(row.get("code")) and any(package != "." and package not in units for package in red)
print(f"validation runs read: {runs}")
print(f"reds answered and named by no unit: {unnamed}")
print(f"re-checks that could not start: {unstarted}")
print(f"runs that answered: {answered}")
