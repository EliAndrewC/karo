# Counts the notes for a task named by its id that wait over a day (STUCK), and since a time the tasks filed to go on from a full one (FILED) and those beyond one a full task (DOUBLE).
import collections, glob, json, re, subprocess, sys, time
from datetime import datetime

git = lambda *a: subprocess.check_output(["git", *a], text=True).strip()
common, top = git("rev-parse", "--git-common-dir"), git("rev-parse", "--show-toplevel")
since = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
stuck = 0
for path in glob.glob(f"{common}/karo-lane/to-file/*.json"):
    with open(path, errors="replace") as file:
        one = json.load(file)
    stuck += bool(one.get("into")) and time.time() - one.get("kept", time.time()) > 86400

new = set(git("log", f"--since=@{int(since)}", "--diff-filter=A", "--name-only", "--format=", "refs/heads/staging", "--", "specs/open/standalone-tasks").split())
new = {path.rsplit("/", 1)[-1] for path in new}
held = collections.defaultdict(list)
for path in glob.glob(f"{top}/specs/*/standalone-tasks/S*.md"):
    with open(path, errors="replace") as task:
        full = re.search(r"^full: S\d+$", task.read().split("\n---", 1)[0], re.M)
    if full:
        held[full[0]].append(path.rsplit("/", 1)[-1])
filed = sum(n in new for names in held.values() for n in names)
double = sum(len(names) > 1 and any(n in new for n in names) for names in held.values())
print(f"STUCK {stuck}\nDOUBLE {double}\nFILED {filed}")
