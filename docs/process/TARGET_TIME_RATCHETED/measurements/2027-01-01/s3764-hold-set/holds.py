# Counts, in the pool's log since a time, the standing holds with no setting logged, and the settings logged.
import json
import subprocess
import sys
from pathlib import Path

since = sys.argv[1] if len(sys.argv) > 1 else ""
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
set_names, sets = set(), 0
for line in (common / "builder-pool.log").read_text(errors="replace").splitlines():
    if '"hold-' not in line:
        continue
    v = json.loads(line)
    if v.get("event") == "hold-set":
        set_names.update(v["names"])
        sets += v["utc"] >= since
held = common / "pool-hold.json"
standing = json.loads(held.read_text()).get("tasks", []) if held.exists() else []
bare = sum(h["utc"] >= since and h["name"] not in set_names for h in standing)
print(f"STANDING-UNLOGGED {bare}")
print(f"SETS {sets}")
