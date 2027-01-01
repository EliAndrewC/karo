# Replays every kept move of karo's running build over the lanes of the served projects: which moves would have asked a start (S3556, `freed_by`),
# and what the lane did by itself before the next move. usage: replay.py
import json, pathlib, subprocess, tomllib

root = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
listed = tomllib.loads(pathlib.Path(root, ".settings/project/projects.toml").read_text())
moves = [x.split("\t") for x in (pathlib.Path.home() / ".cache/l7r-tools/running.log").read_text().splitlines()]


def freed(lines, build):
    opened, over = None, set()
    for x in lines:
        if x["event"] == "batch":
            opened = x["batch"]
        elif x["event"] == "landed":
            over.add(x.get("batch"))
    if opened and opened not in over:
        own = [x for x in lines if x.get("batch") == opened]
        refusals = [x for x in own if "refused" in x]
        last = own[-1]
        return last["event"] == "owed" and ("refused" in last or "repeat" in last) and bool(refusals) \
            and "answer" not in refusals[-1] and refusals[-1].get("build") != build
    said = [x for x in lines if x["event"] in ("unowned", "develop-wait", "batch")]
    return bool(said) and (said[-1]["event"] == "unowned" or said[-1].get("state") == "refused") and said[-1].get("build") != build


asked = held = 0
for name, row in listed["projects"].items():
    log = pathlib.Path(row["path"], ".git/karo-lane/lane.jsonl")
    if name == listed["factory"] or not log.exists():
        continue
    lane = [x for x in map(json.loads, log.open()) if x.get("tier") != "check"]
    for i, (at, _, build) in enumerate(moves):
        held += freed([x for x in lane if x["utc"] <= at], build)
        last = [x for x in lane if x["utc"] <= at and x["event"] in ("start", "stop") and "batch" not in x][-1:]
        if last and last[0].get("why") == "make lane-hold" or not freed([x for x in lane if x["utc"] <= at], build):
            continue
        asked += 1
        until = moves[i + 1][0] if i + 1 < len(moves) else "9"
        then = [f"{x['utc']} {x['event']}" for x in lane if at < x["utc"] < until]
        before = [f"{x['utc']} {x['event']} {x.get('why') or ''}"[:70] for x in last]
        print(f"{name} {at} {build[:10]}: last runner line {before[-1:]}; then {then[:3]}")
print(f"MOVES {len(moves)}, ASKED {asked}, HELD {held - asked}")
