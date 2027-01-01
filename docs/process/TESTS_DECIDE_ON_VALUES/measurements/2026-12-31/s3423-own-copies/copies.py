"""How many copies of one test program ran at once, the red test runs that were out of tasks, and who asks for the running program, since the UTC time given."""
import datetime
import glob
import json
import os
import subprocess
import sys

since = sys.argv[1] if len(sys.argv) > 1 else ""


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True).stdout


common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
most, name, at = 0, "none", "never"
for log in glob.glob(common + "/karo-events/samples/mem-samples*.jsonl"):
    for line in open(log, encoding="utf-8"):
        if '"pid_top"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("utc", "") < since:
            continue
        for top in row["pid_top"]:
            # a test program's name holds underscores, a program of ours hyphens
            if top["comm"].startswith("karo_") and top["procs"] > most:
                most, name, at = top["procs"], top["comm"], row["utc"]
print(f"most copies of one test program at once: {most} ({name}, {at})")
out = 0
began = datetime.datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp() if since else 0
for path in glob.glob(common + "/*/rust-failed/*"):
    # named by the second it was written
    if int(os.path.basename(path).split("-")[0]) >= began:
        text = open(path, encoding="utf-8", errors="replace").read()
        out += "Resource temporarily unavailable" in text or "Cannot fork" in text
print(f"red test runs out of tasks: {out}")
asks = git("grep", "-c", r"own_program::\(path\|exe\|running\)", "develop", "--", "rust").split()
print(f"files that ask for the running program: {len(asks)}")
