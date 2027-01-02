# Counts the category holds standing with no setting logged, and the category and whole-feature settings logged, since a time.
import json
import subprocess
import sys
from pathlib import Path

since = sys.argv[1] if len(sys.argv) > 1 else ""
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
logged, sets = set(), 0
log = common / "builder-pool.log"
for line in log.read_text(errors="replace").splitlines() if log.exists() else []:
    if '"hold-' not in line:
        continue
    v = json.loads(line)
    category = v.get("event") == "hold-category-set"
    feature = v.get("event") == "hold-set" and any(n.isdigit() for n in v["names"])
    if category:
        logged.add(v["category"])
    sets += (category or feature) and v["utc"] >= since
held = common / "pool-categories.json"
standing = json.loads(held.read_text()).get("categories", []) if held.exists() else []
print(f"STANDING-UNLOGGED {sum(c['utc'] >= since and c['name'] not in logged for c in standing)}")
print(f"SETS {sets}")
