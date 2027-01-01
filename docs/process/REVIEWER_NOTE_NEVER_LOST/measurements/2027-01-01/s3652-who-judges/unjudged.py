# Counts, since a start, the notes marked as addressed that no other reader has ruled on, and those ruled on more than twice: unjudged.py <start, UTC>
# PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
import collections
import json
import os
import subprocess
import sys

start = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
last, ruled, rulings = {}, set(), collections.Counter()
for line in open(os.path.join(common, "karo-note-marks", "marks.jsonl")):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("kind") == "ruling":
        ruled.add((row["note"], row["mark"]))
        if row["utc"] >= start:
            rulings[row["note"]] += 1
    elif "state" in row:
        last[row["note"]] = row
addressed = {n: r for n, r in last.items() if r["state"] in ("full", "unmeasured") and r["utc"] >= start}
bare = sorted(n for n, r in addressed.items() if (n, r["utc"]) not in ruled)
often = sorted(n for n, c in rulings.items() if c > 2)
print(f"addressed since {start}: {len(addressed)}")
print(f"UNJUDGED {len(bare)} {' '.join(bare)}")
print(f"RULED OVER TWICE {len(often)} {' '.join(often)}")
print(f"RULINGS {sum(rulings.values())}")
