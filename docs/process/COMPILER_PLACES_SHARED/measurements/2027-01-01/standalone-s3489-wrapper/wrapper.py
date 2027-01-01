# Counts since <UTC time> the compiles that took a place of their own by the compiler wrapper (scripts/gates/rustc-placed.sh), and the crates'
# test runs that had such a compile unfinished when they were recorded, 30 s after their start.
import glob, json, os, sys
from datetime import datetime

since = sys.argv[1]
start = datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp()
places = os.path.expanduser("~/.cache/karo-build-slots")
events = os.environ.get("KARO_EVENTS", "/karo/.git/karo-events")
took = 0
for name in glob.glob(f"{places}/holds*.jsonl"):
    for line in open(name, errors="ignore"):
        if '"rustc-placed"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        took += row.get("ev") == "Token" and row.get("clone") == "rustc-placed" and row["t0"] >= since
stood = [n for n in glob.glob(f"{events}/alive/*.txt") if os.path.getmtime(n) >= start and "rustc-placed.sh" in open(n, errors="ignore").read()]
print(f"compiles by the wrapper: {took}")
print(f"test runs slow on a place: {len(stood)}")
for name in stood[:20]:
    print(" ", os.path.basename(name))
