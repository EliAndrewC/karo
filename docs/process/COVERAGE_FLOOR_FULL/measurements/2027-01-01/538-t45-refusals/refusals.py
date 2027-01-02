# Counts, since a time, coverage runs refused and those refused again over crates a clean run had since taken.
import json, subprocess, sys
from pathlib import Path

since = sys.argv[1] if len(sys.argv) > 1 else "0"
if not since.isdigit():
    from datetime import datetime
    since = datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp()
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
log = Path(common) / "karo-events" / "cover-runs.jsonl"
rows = [json.loads(line) for line in log.read_text().splitlines() if line] if log.exists() else []
rows = [r for r in rows if r["at"] >= float(since)]
refused = [r for r in rows if r["refused"]]
escaped = [r for r in rows if r["escaped"]]
print(f"coverage runs logged: {len(rows)}")
print(f"coverage runs refused: {len(refused)}")
print(f"coverage refusals passed by an escape: {len(escaped)}")
