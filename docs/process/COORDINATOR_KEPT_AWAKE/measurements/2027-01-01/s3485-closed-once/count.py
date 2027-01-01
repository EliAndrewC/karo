"""Holds the tasks closed a day, as make session-turns prints them, to a count of its own of the pool's log.

usage: count.py <since, ISO or a day>
OFF: days since then whose printed count is not the count of distinct tasks first handed in as done on that day, New York's.
EMPTY: days on which a task was handed in and the table has no such row, or none closed.
COUNTED: days whose row was read.
"""
import json
import re
import subprocess
import sys
from collections import Counter
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

HERE = ZoneInfo("America/New_York")


def day(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).astimezone(HERE).strftime("%Y-%m-%d")


since = sys.argv[1]
since = day(since) if "T" in since else since
today = datetime.now(HERE).date()
days = (today - datetime.fromisoformat(since).date()).days + 1
asked = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = Path(subprocess.check_output(asked, text=True).strip())
first = {}
with open(common / "builder-pool.log", encoding="utf-8", errors="replace") as log:
    for line in log:
        if '"done"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("event") != "done" or " " not in row.get("detail", ""):
            continue
        feature, names = row["detail"].split(" ", 1)
        for name in names.split(","):
            whole = name if ":" in name else f"{feature}:{name}"
            if not whole.split(":")[1].startswith("r"):
                first[whole] = min(first.get(whole, row["utc"]), row["utc"])
mine = Counter(day(utc) for utc in first.values())
said = subprocess.check_output(["make", "-s", "session-turns", f"DAYS={days}"], text=True)
table = said[said.index("tasks closed  tokens a task"):]
told = {d: int(n) for d, n in re.findall(r"^(\d{4}-\d\d-\d\d) +(\d+) ", table, re.M) if d >= since}
# today's count moves between the two readings
whole = {d: n for d, n in told.items() if d < str(today)}
off = [f"{d} {n} for {mine[d]}" for d, n in whole.items() if n != mine[d]]
empty = [d for d in mine if since <= d < str(today) and not told.get(d)]
print(f"OFF {len(off)} of {len(whole)} days: {', '.join(off)}")
print(f"EMPTY {len(empty)}: {' '.join(empty)}")
print(f"COUNTED {len(whole)}")
