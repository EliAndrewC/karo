# Counts, in the plan review records since a day (the first word, YYYY-MM-DD...), the verdicts kept on a block of an unfilled stub and those
# on a task's section, and the open tasks whose file holds words over an unfilled stub.
import glob
import json
import re
import subprocess
import sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
stubs = sections = 0
for path in sorted(glob.glob(f"{common}/karo-plan-reviews/*.json")):
    with open(path, encoding="utf-8") as f:
        record = json.load(f)

    def new(entry):
        return isinstance(entry, dict) and str(entry.get("reviewed", "")) >= since

    blocks = record.get("blocks") or {}
    stubs += sum(1 for key, entry in blocks.items() if "(<why: the finding or measurement" in key and new(entry))
    sections += sum(1 for entry in (record.get("tasks") or {}).values() if new(entry))
over = 0
for path in glob.glob("specs/open/**/*.md", recursive=True):
    if not re.search(r"/(F\d+\.)?[ST]\d+[a-z]?\.md$", path) or "/closed/" in path:
        continue
    with open(path, encoding="utf-8") as f:
        text = f.read().split("\n---\n", 1)[-1].strip()
    over += not text.startswith("#") and "- **Approach**: <what changes, where" in text
print(f"verdicts on a stub: {stubs}")
print(f"verdicts on a section: {sections}")
print(f"stubs under other words: {over}")
