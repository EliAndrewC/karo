# Counts the trials looked at and judged, of those set since <start>, whose own reason says that a restore, a stray run or a mistake opened them.
#
# python3 -I looks.py <start, ISO UTC>, from the root of a tree: it reads .tooling/logs/setting-trials.jsonl and writes nothing.
import json
import re
import sys

NOBODYS = re.compile(r"restor|stray|by mistake|by accident|put back", re.IGNORECASE)
start = sys.argv[1]
count = 0
with open(".tooling/logs/setting-trials.jsonl", encoding="utf-8") as log:
    for line in log:
        row = json.loads(line)
        judged = row.get("word") != "NOT JUDGED"
        if judged and row.get("set", "") >= start and NOBODYS.search(row.get("why_set") or ""):
            count += 1
            print(row["trial"], row["why_set"])
print(f"JUDGED THOUGH NOBODY'S MOVE {count}")
