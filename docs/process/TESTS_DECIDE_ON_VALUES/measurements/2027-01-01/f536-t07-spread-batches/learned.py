# Says how far the least processor time of the loop kept now (karo-cache/calm-loop.json, which rust/gate/crates/rustc/src/rustc/lone.rs writes) is above the
# lowest this machine is known to have done it in, for the worse of the builds, and how many rows were learned in batches whose last has a time.
# A row still being learned is not read: it gives no ratio yet.
import json
import os
import subprocess

# the lowest kept on 2027-01-01, in processor seconds, by the processor and the turns of the loop
LOWEST = {
    "Intel(R) Core(TM) Ultra 7 155H 1000000 4 starts": 0.0101954,
    "Intel(R) Core(TM) Ultra 7 155H 4000000 4 starts": 0.0035412,
}
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
with open(os.path.join(common, "karo-cache", "calm-loop.json")) as kept:
    rows = json.load(kept)
known = {key: row for key, row in rows.items() if key in LOWEST and row["loops"] >= 200}
over = [100 * row["cpu"] / LOWEST[key] for key, row in known.items()]
if over:
    print(f"LEAST OVER LOWEST KNOWN PERCENT {max(over):.0f}")
print(f"ROWS IN BATCHES {sum(row.get('batch') is not None for row in rows.values())}")
for key, row in known.items():
    print(f"  {key}: {1000 * row['cpu']:.2f} ms, last batch {row.get('batch')}")
