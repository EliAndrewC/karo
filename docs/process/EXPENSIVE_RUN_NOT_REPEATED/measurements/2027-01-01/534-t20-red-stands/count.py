# Counts, in karo's lane log and attempt logs, the reds answered from a kept one and the lint or coverage reds a second run passed.
# usage: count.py [start, as 2027-01-01T00:00:00Z]. STOOD: lines saying a kept red answered, in attempt logs written since start;
# FLIPPED: re-checks since start that ran a lint or coverage step again and passed it.
import datetime, json, pathlib, subprocess, sys

start = sys.argv[1] if len(sys.argv) > 1 else "2027-01-01T00:00:00Z"
since = datetime.datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
lane = pathlib.Path(common, "karo-lane")
stood = 0
for log in lane.glob("attempts/*.log"):
    if log.stat().st_mtime >= since:
        text = log.read_text(errors="replace")
        stood += text.count("its last red stands") + text.count("is still red - the same test binary")
flipped = 0
if (lane / "lane.jsonl").exists():
    for line in (lane / "lane.jsonl").open():
        x = json.loads(line)
        ran = json.dumps(x.get("checks", []))
        flipped += x.get("event") == "recheck" and x.get("utc", "") >= start and x.get("code") == 0 and ("STEP=lint" in ran or "STEP=cover" in ran)
print(f"STOOD {stood}, FLIPPED {flipped}")
