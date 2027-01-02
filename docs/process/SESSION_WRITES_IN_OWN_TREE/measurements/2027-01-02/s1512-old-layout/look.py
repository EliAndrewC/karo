# Counts the files under the main checkout's old `.clones/`, the edits clone-sync refused in the trees of today, and its edits read, since a time.
# Usage: look.py <start, as 2027-01-02T10:00:00Z>
import os
import subprocess
import sys

start = sys.argv[1][:19]
ask = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
main = os.path.dirname(subprocess.run(ask, capture_output=True, text=True, check=True).stdout.strip())
files = sum(len(names) for _, _, names in os.walk(os.path.join(main, ".clones")))
asked = ["make", "-s", "guard-log", "GUARD=clone-sync", "SINCE=" + start[:10]]
said = subprocess.run(asked, capture_output=True, text=True, check=True).stdout
rows = [w for w in map(str.split, said.splitlines()) if len(w) > 3 and w[2] == "clone-sync" and w[0] >= start]
# a test's world under /tmp is no session's edit
rows = [w for w in rows if not any(p.startswith("/tmp/") for p in w[4:])]
refused = [w[3] for w in rows if w[3].startswith("blocked/")]
old = refused.count("blocked/old-layout-path")
print(f"files under the old layout {files}")
print(f"other edits refused {len(refused) - old}")
print(f"edits refused under the old layout {old}")
print(f"firings read {len(rows)}")
