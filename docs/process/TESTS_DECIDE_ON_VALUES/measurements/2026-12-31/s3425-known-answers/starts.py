# starts.py [<date or time>]: the git starts of lane_flow's whole green test runs since then, from the gate's log: the middle one, and how many.
import glob, json, statistics, subprocess, sys
since = sys.argv[1] if len(sys.argv) > 1 else ""
git = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(git, capture_output=True, text=True, check=True).stdout.strip()
runs = []
for log in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(log, errors="replace"):
        if '"git_starts"' not in line or "crates/lane_flow" not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        whole = row.get("crates") == ["rust/gate/crates/lane_flow"] and "only" not in row
        if whole and row.get("code") == 0 and row.get("t", "") >= since:
            runs.append(row["git_starts"])
print("GIT STARTS", statistics.median_low(runs) if runs else 0)
print("RUNS READ", len(runs))
