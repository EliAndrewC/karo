# Lists every setting that limits how much runs at once or when a thing starts: each time it was tightened, whether that was undone, and each time the lane was held.
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at
# Usage: python3 limits.py [<ISO UTC the tightenings are read from, the last look's day>]; run anywhere in the repository; it only reads.
import json
import re
import subprocess
import sys

# Each limit, and the sign of a tighter value: -1 where a lower one runs less, 1 where a higher one does.
LIMITS = {
    "builders": -1, "builders-light": -1, "tree-spare": -1, "research-trees": -1, "step-up-builders": -1,
    "compiler-places": -1, "critical-places": 1, "short-places": 1, "build-wide": -1, "embed-places": -1, "record-places": -1,
    "start-room-mib": 1, "start-stall-pct": -1, "other-cpu-cores": -1, "other-quiet-s": 1, "step-gap-s": 1,
}
FILES = ["dev/switches.json", "docs/settings/switches.json", ".settings/switches.json", ".settings/switches.toml"]
SINCE = sys.argv[1] if len(sys.argv) > 1 else "2026-11-28"


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, check=True).stdout


TOP = git("rev-parse", "--show-toplevel").strip()
COMMON = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
knobs = json.load(open(f"{TOP}/.settings/knobs.json"))
places = {k: knobs[k]["place"].split(":")[0] for k in LIMITS if k in knobs}


def entries(path, text):
    if path.endswith(".json"):
        for name, at in json.loads(text).items():
            if isinstance(at, dict) and "state" in at:
                yield name, at["state"], at.get("why", ""), at.get("utc", "")
        return
    for name, body in re.findall(r"^\[([a-z-]+)\]\n((?:[a-z]+ = .*\n?)*)", text, re.M):
        at = dict(re.findall(r'^([a-z]+) = "(.*)"$', body, re.M))
        yield name, at.get("state", ""), at.get("why", ""), at.get("utc", "")


# An entry carries the time it was set at, so a branch that holds an older copy of the file adds no set of its own.
sets = {k: {} for k in LIMITS}
for path in FILES:
    for commit in git("log", "--no-merges", "--format=%H", "--", f":/{path}").split():
        shown = subprocess.run(["git", "show", f"{commit}:{path}"], capture_output=True, text=True)
        if shown.returncode:
            continue
        for name, state, why, utc in entries(path, shown.stdout):
            if name in LIMITS and re.fullmatch(r"[0-9.]+", str(state)):
                sets[name][utc] = (float(state), why)
tightened = undone = 0
print(f"TIGHTENED since {SINCE}:")
for name, moves in sets.items():
    line = sorted(moves.items())
    for (_, (before, _)), (utc, (value, why)) in zip(line, line[1:]):
        if utc < SINCE or (value - before) * LIMITS[name] <= 0:
            continue
        back = next((u for u, (v, _) in line if u > utc and (v - before) * LIMITS[name] <= 0), None)
        tightened += 1
        undone += back is not None
        print(f"- {utc} {name} {before:g} to {value:g}, {'undone ' + back if back else 'NOT UNDONE'}: {why}")
holds = []
with open(f"{COMMON}/karo-lane/lane.jsonl") as log:
    for row in log:
        if '"event":"hold"' in row and (at := json.loads(row))["utc"] >= SINCE:
            holds.append(f"- {at['utc']} {at['reason']}")
print(f"THE LANE HELD since {SINCE}:", *holds, sep="\n")
print("EVERY LIMIT, the value last set (the default of the list where none ever was), its sets on record and its place:")
for name, moves in sets.items():
    last = sorted(moves.items())[-1] if moves else None
    print(f"- {name}: {f'{last[1][0]:g}' if last else knobs.get(name, {}).get('default', '?')}, {len(moves)} sets, {places.get(name, 'not on the list')}")
print(f"LIMITS {len(LIMITS)} NEVER MOVED {sum(not m for m in sets.values())} TIGHTENED {tightened} UNDONE {undone} HOLDS {len(holds)}")
