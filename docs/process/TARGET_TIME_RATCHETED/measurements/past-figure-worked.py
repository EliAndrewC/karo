# Counts, over the looks at finished tasks since a time: the percent of times that a figure of the session's own was past its limit, the wakes made for
# such a figure, and the tasks that a look filed for one or put forward.
import json
import subprocess
import sys

FIGURES = {"turns-an-hour": ("turns", "rate"), "refusals-ten": ("refusals", "rate"), "rule-repeats": ("repeats", "times")}
start = sys.argv[1]
common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
    capture_output=True, text=True, check=True).stdout.strip()


def rows(name):
    with open(f"{common}/karo-lane/{name}", encoding="utf-8") as f:
        for line in f:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if isinstance(row, dict):
                yield row


looks = list(rows("pace.jsonl"))
had = past = 0
for r in looks:
    if r.get("utc", "") < start:
        continue
    for figure, (key, rate) in FIGURES.items():
        if (r.get(key) or {}).get(rate) is None:
            continue
        had += 1
        past += figure in (r.get("past") or {}) or figure in (r.get("held") or {})
woken = sum(
    1 for r in rows("lane.jsonl")
    if r.get("event") == "owed" and r.get("utc", "") >= start
    and any(str(r.get("why", "")).startswith(f"pace-{f}") for f in (*FIGURES, "raised")))
used = sum(
    len(r.get("raised") or [])
    + sum(1 for f in FIGURES if str(r["answers"].get(f, "")).startswith("CAUSE "))
    for r in looks if r.get("answered", "") >= start)
print(f"PAST_PERCENT {100 * past / max(had, 1):.0f} of {had}")
print(f"WOKEN {woken}")
print(f"USED {used}")
