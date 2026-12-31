# The three figures of 532 T55's looks: python3 answers.py <start, ISO UTC>. Over promotion's runs of a project's tests since the start: how
# many reds had a test that failed twice whose package answered `broke`, its failed tests not named; how many passes were refused for want of
# an answer; how many runs answered in the one form. Reads the attempts' files, writes nothing.
import datetime
import json
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
COMMON = subprocess.run(["git", "-C", str(HERE), "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
START = datetime.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
AGAIN = "rust-checks: AGAIN "
unnamed = refused = answered = 0
for log in pathlib.Path(COMMON, "karo-lane/attempts").glob("check-*.log"):
    if not re.fullmatch(r"check-\d+\.log", log.name) or log.stat().st_mtime < START:
        continue
    for run in log.read_text(errors="replace").split("== make check-tier ")[1:]:
        if not run.startswith("rust-changed"):
            continue
        lines = run.splitlines()
        answered += any(line.startswith("answer: test") and " done " in line for line in lines)
        refused += any(line.startswith("lane: ") and "passed without an answer" in line for line in lines)
        broke = {line.split("\t")[1] for line in lines if line.startswith("answer: test broke\t")}
        again = [json.loads(line[len(AGAIN):]) for line in lines if line.startswith(AGAIN)]
        unnamed += any(r["failed"] and r["crate"] in broke for r in again)
print(f"reds that name no failed test: {unnamed}")
print(f"passes refused for no answer: {refused}")
print(f"runs that answered: {answered}")
