# Counts the memory samples since a time whose largest process was a terminal capture (`script` or `claude attach`) holding over 1 GiB.
import glob
import json
import subprocess
import sys

since = sys.argv[1][:16]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True)
read = held = 0
for path in glob.glob(git.stdout.strip() + "/karo-events/samples/mem-samples*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("utc", "")[:16] < since:
                continue
            read += 1
            capture = row.get("top") == "script" or "claude attach" in row.get("top_args", "")
            held += capture and row.get("top_rss", 0) > 1 << 30
print(f"samples read {read}, a terminal capture past 1 GiB in {held}")
