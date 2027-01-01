# Counts how builders met the refusal of a slow new test since a time: the runs it turned red, the tests refused at 100 ms, and how many slow tests stand let by on a comment.
# refused.py [<since, an ISO time; else 3 days ago>]: the event log's `test` lines, and the two comments in the tree's Rust files.
import datetime
import glob
import json
import os
import subprocess
import sys


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True).stdout


ago = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=3)
since = sys.argv[1][:19] if len(sys.argv) > 1 else ago.strftime("%Y-%m-%dT%H:%M:%S")
common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
reds, tests, alone, took = 0, set(), 0, 0.0
start = datetime.datetime.fromisoformat(since + "+00:00").timestamp()
for log in glob.glob(os.path.join(common, "karo-events", "*.jsonl")):
    if os.path.getmtime(log) < start:
        continue
    with open(log, errors="replace") as lines:
        for line in lines:
            if '"slow_new"' not in line and '"slow-alone"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            # the tests of trial.sh are a trial, no builder's work
            if row.get("t0", "") < since or row.get("crates") == ["rust/gate/crates/author"]:
                continue
            if row.get("step") == "slow-alone":
                ends = [datetime.datetime.fromisoformat(row[k].replace("Z", "+00:00")) for k in ("t0", "t1")]
                alone, took = alone + 1, took + (ends[1] - ends[0]).total_seconds()
            elif row.get("code"):
                reds += 1
                tests.update((row.get("task"), t) for t in row["slow_new"])
top = git("rev-parse", "--show-toplevel").strip()


# a comment directly above a test: this check's own sources speak of both forms in strings
def held(form):
    found = git("-C", top, "grep", "-hE", rf"^\s*// {form}", "--", "rust/**.rs")
    return len(found.splitlines())


print(f"RUNS RED AT 100 MS {reds}\nTESTS REFUSED AT 100 MS {len(tests)}")
print(f"SIGNED {held('SLOW, SIGNED:')}\nTAGGED {held('SLOW: ')}")
print(f"TIMED ALONE {alone} runs, {took / 60:.1f} minutes")
