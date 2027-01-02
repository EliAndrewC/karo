# Counts, in the kept looks since a time, the longest waits put under the wrong kind of promotion, the looks whose two waits do not add up, and the changes told apart.
import json
import subprocess
import sys
from datetime import datetime
from pathlib import Path


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, check=True).stdout


def secs(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


NONE, WITH = "wait-to-develop-no-problem-min", "wait-to-develop-problem-min"
since = sys.argv[1] if len(sys.argv) > 1 else ""
common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())
rows = Path(sys.argv[2]) if len(sys.argv) > 2 else common / "karo-lane/pace.jsonl"
looks = []
for line in rows.read_text(errors="replace").splitlines():
    v = json.loads(line)
    if v.get("utc", "") >= since and (v.get("promotion") or {}).get("longest_of"):
        looks.append(v["promotion"])
# each promotion by the lane's log, read here apart from the code that is judged: its beginning, its end, and whether a check was red or a repair sent
ran = {}
for line in (common / "karo-lane/lane.jsonl").read_text(errors="replace").splitlines():
    if '"check-' not in line:
        continue
    v = json.loads(line)
    own = v.get("id") or v.get("batch") or ""
    if v["event"] == "snapshot" and own.startswith("check-"):
        ran.setdefault(own, {"from": secs(v["utc"]), "to": None, "bad": False})
    elif own in ran:
        p = ran[own]
        if v["event"] in ("moved", "promoted"):
            p["to"] = secs(v["utc"])
        sent = v["event"] == "move" and v.get("move") == "dispatch"
        p["bad"] |= sent or v["event"] == "run" and (v.get("code", 0) != 0 or bool(v.get("repair")))
ran = sorted(ran.values(), key=lambda p: p["from"])
bad = [(p["from"], p["to"] or (ran[n + 1]["from"] if n + 1 < len(ran) else float("inf"))) for n, p in enumerate(ran) if p["bad"]]
wrong, read = 0, 0
for p in looks:
    for kind, named in p["longest_of"].items():
        for name in named:
            minutes, rest = name.split(" min: ", 1)
            landed = int(git("show", "-s", "--format=%ct", rest.split(" ")[0]))
            # the minutes are rounded, so a wait that met a problem by under a minute is taken either way
            near, far = [any(a < landed + float(minutes) * 60 + by and landed < b + by for a, b in bad) for by in (-60, 60)]
            read += 1
            wrong += near == far and (kind == WITH) != near
off = sum(
    p["with_problem"] + p["without_problem"] != p["changes"]
    or (p["with_problem"] > 0) != (WITH in p)
    or (p["without_problem"] > 0) != (NONE in p)
    for p in looks
)
print(f"WAITS-READ {read}")
print(f"WRONG-KIND {wrong}")
print(f"KINDS-NOT-ADDED-UP {off}")
print(f"CHANGES-TOLD-APART {sum(p['with_problem'] + p['without_problem'] for p in looks)}")
