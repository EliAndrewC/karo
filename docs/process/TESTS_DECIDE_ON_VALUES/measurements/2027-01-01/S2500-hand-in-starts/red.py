# red.py [<date or time>]: how many of promotion's test runs of land_hand_in alone since then were red, from the gate's log, and how many it read.
import glob, json, subprocess, sys
since = sys.argv[1] if len(sys.argv) > 1 else ""
git = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(git, capture_output=True, text=True, check=True).stdout.strip()
codes = []
for log in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(log, errors="replace"):
        if '"check-tier"' not in line or "crates/land_hand_in" not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        own = row.get("crates") == ["rust/gate/crates/land_hand_in"] and row.get("step") == "test"
        if own and row.get("t0", "") >= since:
            codes.append(row.get("code"))
print("RED RUNS", sum(c != 0 for c in codes))
print("RUNS READ", len(codes))
