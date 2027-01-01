# counts news items for the GM laid within an hour of one another that name one clock time: one event standing twice
import json, re, subprocess, sys
from datetime import datetime
common = subprocess.run(["git", "rev-parse", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
rows = [json.loads(l) for l in open(common + "/karo-owed.jsonl") if l.startswith("{")]
rows = [r for r in rows if r.get("gm") and r.get("utc", "") >= since]
at = lambda r: datetime.fromisoformat(r["utc"].replace("Z", "+00:00")).timestamp()
clocks = lambda r: set(re.findall(r"\b\d{1,2}:\d\d\b", r["gm"]))
pairs = [(a, b) for i, a in enumerate(rows) for b in rows[i + 1:] if abs(at(b) - at(a)) <= 3600 and clocks(a) & clocks(b)]
print("pairs on one time", len(pairs))
print("news laid", len(rows))
