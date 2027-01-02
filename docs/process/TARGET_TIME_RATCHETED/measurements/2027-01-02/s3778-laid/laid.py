# Counts, in the kept looks since a time, the longest waits that are work develop already held, the looks without a wait, and the paperwork told apart.
import json
import subprocess
import sys
from pathlib import Path


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, check=True).stdout


since = sys.argv[1] if len(sys.argv) > 1 else ""
common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())
looks = []
for line in (common / "karo-lane/pace.jsonl").read_text(errors="replace").splitlines():
    v = json.loads(line)
    if v.get("utc", "") >= since and v.get("promotion"):
        looks.append(v["promotion"])
# the files that each commit of the lane's own laid onto develop, and when
own = []
for block in git("log", "develop", "--no-merges", "--since=14 days ago", "--grep=^file-staged: staging's ", "--name-only", "--format=%x01%ct %s").split("\x01")[1:]:
    head, *files = block.strip().split("\n")
    at, subject = head.split(" ", 1)
    if " laid onto develop " in subject:
        own.append((int(at), subject.split("staging's ")[1].split(" ")[0], {f for f in files if f}))
wrong = []
for name in {w for p in looks for w in p.get("longest", [])}:
    minutes, rest = name.split(" min: ", 1)
    sha, _, subject = rest.partition(" ")
    if subject.startswith(("take develop: ", "file-staged: develop's ", "staging linked to develop ")):
        wrong.append(name)
        continue
    landed = int(git("show", "-s", "--format=%ct", sha))
    files = set(git("show", "--format=", "--first-parent", "--name-only", sha).split("\n")) - {""}
    for at, of, laid in own:
        if landed <= at < landed + (float(minutes) - 5) * 60 and files and files <= laid:
            if subprocess.run(["git", "merge-base", "--is-ancestor", sha, of]).returncode == 0:
                wrong.append(name)
                break
print(f"LAID-AMONG-LONGEST {len(wrong)}")
print(f"LOOKS-WITHOUT-A-WAIT {sum(p.get('changes', 0) > 0 and 'wait-to-develop-min' not in p for p in looks)}")
print(f"PAPERWORK-TOLD {sum(p.get('laid', 0) for p in looks)}")
