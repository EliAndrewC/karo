# Counts the pushes past the gate that no make expedite made, the full gates it left owed over a day, and its expedites, since a time.
# Usage: looks.py <start, as 2026-12-31T03:15:00Z>
import datetime, json, os, subprocess, sys

start = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()


def rows(path, word):
    for line in open(path, errors="replace") if os.path.exists(path) else []:
        if word in line:
            try:
                yield json.loads(line)
            except ValueError:
                continue


day_ago = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=1)).strftime("%Y-%m-%dT%H:%M:%SZ")
owed = [r for r in rows(common + "/karo-owed.jsonl", "the change was expedited past it") if r["utc"] >= start]
made = [r for r in owed if r.get("done_note") != "nothing was pushed"]
late = [r for r in made if r["state"] == "open" and r["utc"] < day_ago]
asked = ["make", "--no-print-directory", "guard-log", "GUARD=gated-check", "EVENT=escaped", "SINCE=" + start[:10]]
said = subprocess.run(asked, capture_output=True, text=True, check=True).stdout.splitlines()
past = [l for l in said if "escaped/expedite-ok" in l and l[:19] >= start[:19]]
print("pushes past the gate by hand: %d" % max(len(past) - len(owed), 0))
print("full gates owed over a day: %d" % len(late))
print("expedites: %d" % len(made))
