# Counts the switch categories standing with no set line in the pool's log, and those told as held though their switch is open.
import json
import subprocess
import tomllib
from pathlib import Path

common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
record = tomllib.loads((common.parent / ".settings/switches.toml").read_text())
standing = {"research": record.get("research", {}).get("state") == "deferred", "map": str(record.get("map-work", {}).get("state")) == "off"}
told = dict.fromkeys(standing, False)
log = common / "builder-pool.log"
for line in log.read_text(errors="replace").splitlines() if log.exists() else []:
    if '"hold-category-' not in line:
        continue
    v = json.loads(line)
    if v.get("category") in told:
        told[v["category"]] = v["event"] == "hold-category-set"
print(f"STANDING-UNLOGGED {sum(standing[c] and not told[c] for c in standing)}")
print(f"LIFT-UNLOGGED {sum(told[c] and not standing[c] for c in standing)}")
