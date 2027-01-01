# What one crate more costs a promotion, by a least-squares line through its runs' Rust minutes, and how long each repair of develop's own red in a named crate took until the next promotion: python3 -I cost.py <from utc> <crate> ...
import json
import os
import re
import subprocess
import sys

COMMON = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
LANE = os.path.join(COMMON, "karo-lane")
rows = [json.loads(line) for line in open(os.path.join(LANE, "lane.jsonl"))]
seen = []
for row in rows:
    if row["utc"] < sys.argv[1] or row.get("event") != "run" or row.get("tier") != "check":
        continue
    took = {c["target"]: c["minutes"] for c in row.get("checks", [])}
    if "rust-changed" not in took:
        continue
    try:
        log = open(row["attempt"], errors="replace").read()
    except OSError:
        continue
    ran = len(re.findall(r"rust-checks: test on \S+: test result", log))
    flow = float("lane_flow: test result" in log)
    rust = took.pop("rust-changed")
    seen.append(((1.0, float(ran), flow), rust, rust > max(took.values(), default=0)))
# the normal equations of minutes = a + b * crates + c * lane_flow
grid = [[sum(x[i] * x[j] for x, _, _ in seen) for j in range(3)] + [sum(x[i] * y for x, y, _ in seen)] for i in range(3)]
for i in range(3):
    pivot = grid[i][i]
    grid[i] = [v / pivot for v in grid[i]]
    for j in range(3):
        if j != i:
            by = grid[j][i]
            grid[j] = [v - by * w for v, w in zip(grid[j], grid[i])]
a, b, c = (round(line[3], 2) for line in grid)
print(f"runs {len(seen)}: minutes = {a} + {b} a crate + {c} with lane_flow; the Rust tests were the longest check in {sum(1 for s in seen if s[2])}")
utcs = [r["utc"] for r in rows if r.get("event") == "promoted" and r.get("tier") == "check"]
for line in open(os.path.join(LANE, "repairs.jsonl")):
    row = json.loads(line)
    units = [u for u in row.get("units", []) for n in sys.argv[2:] if u.startswith(f"rust/gate/crates/{n} ")]
    if row["utc"] > "2026-12-26T18:28" and units:
        after = next((u for u in utcs if u > row["utc"]), "none")
        print(row["repair"], row["why"], "red", row["utc"], "next promoted", after, units)
