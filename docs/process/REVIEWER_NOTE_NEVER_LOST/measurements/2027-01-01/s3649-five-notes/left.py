# Lists what builders' reports say they left with neither a task that holds it nor a reason: left.py <git common dir> <first day> <last day>
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at
import glob
import os
import re
import sys
import time

common, first, last = sys.argv[1:4]
HEAD = re.compile(r"^([A-Z][A-Z -]{2,}[A-Z])\b(?:[^:]*:|.*$)(.*)")
NONE = re.compile(r"^\W*(none|nothing|no part|n/a)\b", re.I)
TASK = re.compile(r"\b(S\d{2,5}|T\d{2,4})\b")
WHY = re.compile(r"drop|declin|not owed|withdrawn|by design|ruled|folded|fixed|already|not needed|rejected", re.I)
reports = parts = held = reason = 0
bare = []
for path in sorted(glob.glob(os.path.join(common, "karo-reports", "*.md"))):
    day = time.strftime("%Y-%m-%d", time.gmtime(os.path.getmtime(path)))
    name = os.path.basename(path)
    if not first <= day <= last or "-ended-" in name:
        continue
    reports += 1
    field, items = "", []
    for line in open(path, errors="replace"):
        head = HEAD.match(line)
        if head:
            field = head.group(1)
            if field == "NOT BUILT":
                items.append(head.group(2).strip())
        elif field == "NOT BUILT" and line.strip():
            if re.match(r"^\s*[-*] ", line):
                items.append(line.strip())
            elif items:
                items[-1] += " " + line.strip()
    for item in items:
        if not item or NONE.match(item):
            continue
        parts += 1
        if TASK.search(item):
            held += 1
        elif WHY.search(item):
            reason += 1
        else:
            bare.append((day, name, item))
for day, name, item in bare:
    print(f"{day} {name}: {item[:400]}")
print(f"reports {reports}, parts left {parts}, naming a task {held}, giving a reason {reason}, neither {len(bare)}")
