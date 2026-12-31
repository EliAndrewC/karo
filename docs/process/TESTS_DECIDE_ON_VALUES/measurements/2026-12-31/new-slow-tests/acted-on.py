# Counts the new tests of 100 ms or more that builders' runs named, and how many of them the same task's last run of that crate named still.
# acted-on.py [<days>, 3]: from the event log's `test` lines (`slow_new`, which rust/gate/crates/rustc/src/rustc/new_slow.rs gives).
import datetime
import glob
import json
import os
import subprocess
import sys

days = float(sys.argv[1]) if len(sys.argv) > 1 else 3.0
since = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=days)
since = since.strftime("%Y-%m-%dT%H:%M:%S")
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
named, last = {}, {}
for log in glob.glob(os.path.join(common, "karo-events", "*.jsonl")):
    if os.path.getmtime(log) < datetime.datetime.now().timestamp() - days * 86400:
        continue
    with open(log, errors="replace") as lines:
        for line in lines:
            if '"step":"test"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("t0", "") < since or row.get("make") not in ("builder-checks", "rust-test"):
                continue
            # a red run for another reason may not have come to the timing; one that refused a test has it
            if row.get("code") != 0 and not row.get("slow_new"):
                continue
            at = (row.get("task") or row.get("clone"), " ".join(row.get("crates", [])))
            slow = set(row.get("slow_new", []))
            named.setdefault(at, set()).update(slow)
            # a run of tests asked by name may leave the slow one out
            if row["make"] == "builder-checks" or slow:
                last[at] = max(last.get(at, ("", set())), (row["t0"], slow), key=lambda r: r[0])
total = sum(map(len, named.values()))
left = sum(len(slow) for _, slow in last.values())
print(f"NAMED {total}\nLEFT SLOW {left}\nLEFT PERCENT {round(100 * left / total) if total else 0}")
