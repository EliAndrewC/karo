# Counts, since a time, the runner's filings left written and not on staging (LEFT), its tasks that say what another of their mark says (DOUBLE) and the filings task-add committed (FILED).
import collections, glob, json, re, subprocess, sys
from datetime import datetime

git = lambda *a: subprocess.check_output(["git", *a], text=True).strip()
common, top = git("rev-parse", "--git-common-dir"), git("rev-parse", "--show-toplevel")
since = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
LEFT = ("NOT committed (", "NOT filed onto staging", "is written and not on staging")
left = 0
with open(f"{common}/karo-lane/lane.jsonl", errors="replace") as log:
    for text in log:
        try:
            row = json.loads(text)
        except ValueError:
            continue
        said = str(row.get("line", ""))
        if row.get("event") == "owed" and "could not be filed" in said and any(w in said for w in LEFT):
            left += float(row.get("at") or 0) >= since

new = set(git("log", f"--since=@{int(since)}", "--diff-filter=A", "--name-only", "--format=", "refs/heads/staging", "--", "specs/open/standalone-tasks").split())
new = {path.rsplit("/", 1)[-1] for path in new}
held = collections.defaultdict(list)
for path in glob.glob(f"{top}/specs/*/standalone-tasks/S*.md"):
    with open(path, errors="replace") as task:
        text = task.read()
    mark = re.search(r"^(?:watch|again): .*$", text.split("\n---", 1)[0], re.M)
    if mark:
        name = path.rsplit("/", 1)[-1]
        # its first paragraph past the heading, which quotes what was found
        body = re.search(r"^### .*\n+(.*)$", text, re.M)
        held[mark[0], body[1] if body else name].append(name)
double = sum(len(names) > 1 and any(n in new for n in names) for names in held.values())
filed = git("log", f"--since=@{int(since)}", "--format=%s", "--grep=filed from .* onto staging at once (477 T542)", "refs/heads/staging")
print(f"LEFT {left}\nDOUBLE {double}\nFILED {len(filed.splitlines())}")
