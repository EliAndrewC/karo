# Lists each time a limit on how much runs at once was lowered, its reason, and whether it stood as high again later.
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at
# Usage: python3 lowered.py [<ISO date the sets are read from>]; run anywhere in the repository; it only reads.
import re
import subprocess
import sys

LIMITS = ("builders", "builders-light", "compiler-places", "research-trees")
SINCE = sys.argv[1] if len(sys.argv) > 1 else "2026-11-28"
log = subprocess.run(
    ["git", "log", "--reverse", "--date-order", "--format=%aI%x09%s", "-E", "--grep=^chore: tiers (" + "|".join(LIMITS) + ")="],
    capture_output=True, text=True, check=True).stdout
sets, seen = {k: [] for k in LIMITS}, set()
for line in log.splitlines():
    when, subject = line.split("\t", 1)
    found = re.match(r"chore: tiers ([a-z-]+)=(\d+) - (.*)", subject)
    if not found or (when, subject) in seen:
        continue
    seen.add((when, subject))
    sets[found[1]].append((when, int(found[2]), found[3]))
total = lowered = unreturned = 0
for name, moves in sets.items():
    moves.sort()
    for at in range(1, len(moves)):
        when, value, why = moves[at]
        if when < SINCE:
            continue
        total += 1
        before = moves[at - 1][1]
        if value >= before:
            continue
        lowered += 1
        back = next((m[0] for m in moves[at + 1:] if m[1] >= before), None)
        unreturned += back is None
        print(f"{when} {name} {before} to {value}, {'as high again ' + back if back else 'NOT AS HIGH SINCE'}: {why}")
print(f"SETS {total} LOWERED {lowered} NOT AS HIGH SINCE {unreturned}; now " + ", ".join(f"{k} {v[-1][1]}" for k, v in sets.items() if v))
