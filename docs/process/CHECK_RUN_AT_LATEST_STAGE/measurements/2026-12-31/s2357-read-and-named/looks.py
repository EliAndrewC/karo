# Two figures of S2357's look: python3 -I looks.py <start, ISO UTC>. Of promotion's runs since then: the median minutes of the Rust
# tests, and how many tested a crate only because it names what the change altered. Reads the lane's log and its runs' logs, writes nothing.
import json
import os
import statistics
import subprocess
import sys

START = sys.argv[1]
WORDS = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(WORDS, capture_output=True, text=True, check=True).stdout.strip()
minutes, named = [], 0
for line in open(os.path.join(common, "karo-lane/lane.jsonl")):
    row = json.loads(line)
    if row["utc"] < START or row.get("event") != "run" or row.get("tier") != "check":
        continue
    took = [c["minutes"] for c in row.get("checks", []) if c["target"] == "rust-changed"]
    if not took:
        continue
    minutes += took
    try:
        with open(row["attempt"], errors="replace") as log:
            named += any("name a public item the change altered and are tested too" in said for said in log)
    except OSError:
        pass
print("promotion runs:", len(minutes))
print("median rust-changed minutes:", round(statistics.median(minutes), 2) if minutes else 0)
print("runs with a caller tested:", named)
