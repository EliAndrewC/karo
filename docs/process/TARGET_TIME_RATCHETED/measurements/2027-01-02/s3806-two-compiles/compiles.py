# Counts, in the kept looks since a time, those whose minutes of compiling stand under the wrong kind of promotion, those whose two kinds do not add up, and the changes told apart.
import json
import subprocess
import sys
from datetime import datetime
from pathlib import Path


def secs(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


NONE, WITH = "compile-no-problem-min-a-change", "compile-problem-min-a-change"
COUNTS = {NONE: "code_without_problem", WITH: "code_with_problem"}
since = sys.argv[1] if len(sys.argv) > 1 else ""
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
rows = Path(sys.argv[2]) if len(sys.argv) > 2 else common / "karo-lane/pace.jsonl"
looks = []
for line in rows.read_text(errors="replace").splitlines():
    v = json.loads(line)
    if v.get("utc", "") >= since and (v.get("promotion") or {}).get("compiled_of"):
        looks.append(v)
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
all_of = [(p["from"], p["to"] or (ran[n + 1]["from"] if n + 1 < len(ran) else float("inf")), p["bad"]) for n, p in enumerate(ran)]
builds = []
for log in (common / "karo-events").glob("*.jsonl") if looks else []:
    for line in log.open(errors="replace"):
        if '"check-tier"' in line and '"build"' in line:
            v = json.loads(line)
            if (v.get("src"), v.get("make"), v.get("step")) == ("rust", "check-tier", "build"):
                builds.append((secs(v["t0"]), secs(v["t1"])))
wrong = off = 0
for v in looks:
    p, begun, now = v["promotion"], secs(v["since"]), secs(v["utc"])
    red = open_still = 0
    for a, b in builds:
        if begun <= a and b <= now:
            at = [(to, bad) for x, to, bad in all_of if x <= a < to]
            red += (b - a) / 60 if any(bad for _, bad in at) else 0
            # a promotion still under way at the look may have met its problem only after it
            open_still += (b - a) / 60 if any(to > now for to, _ in at) else 0
    wrong += abs(p["compiled_of"][WITH]["min"] - red) > 0.5 + open_still
    added = sum(k["min"] for k in p["compiled_of"].values())
    off += abs(added - p["compile_min"]) > 0.01 or any((p[n] > 0) != (k in p) for k, n in COUNTS.items())
print(f"LOOKS-READ {len(looks)}")
print(f"LOOKS-WRONG-KIND {wrong}")
print(f"KINDS-NOT-ADDED-UP {off}")
print(f"CHANGES-TOLD-APART {sum(v['promotion'][n] for v in looks for n in COUNTS.values())}")
