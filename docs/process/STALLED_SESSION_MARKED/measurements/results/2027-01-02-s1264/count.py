# Reads the lane's log and the look's own state: the longest minutes a kind told of since a time had stood before it was told (LONGEST), the lines (TOLD), those that ended some (ENDED) and whether the look ran within the hour (LOOKED).
import json, re, subprocess, sys, time

common = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip()
since, longest, told, ended = sys.argv[1], 0, 0, 0
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for line in log:
        if '"unwatched"' not in line:
            continue
        one = json.loads(line)
        if one.get("why") != "unwatched" or one["utc"] < since:
            continue
        told += 1
        ended += one["ended"] > 0
        if not one.get("info"):
            longest = max(longest, int(re.search(r" for (\d+) minutes", one["line"])[1]))
try:
    with open(f"{common}/karo-lane/unwatched.json") as state:
        looked = int(time.time() - json.load(state)["at"] < 3600)
except OSError:
    looked = 0
print(f"LONGEST {longest}\nTOLD {told}\nENDED {ended}\nLOOKED {looked}")
