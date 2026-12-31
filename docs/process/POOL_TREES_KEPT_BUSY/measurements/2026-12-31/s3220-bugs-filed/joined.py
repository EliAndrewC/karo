# The bugs filed on staging since START (a UTC time) while the designated work of now stands, against what `make designate` lists.
import json, re, subprocess, sys
from datetime import datetime


def out(*words):
    return subprocess.run(words, capture_output=True, text=True, check=True).stdout


common = out("git", "rev-parse", "--path-format=absolute", "--git-common-dir").strip()
try:
    record = json.load(open(common + "/pool-designated.json"))
except FileNotFoundError:
    record = None
outside = lesser = marked = 0
if record:
    at = lambda t: datetime.fromisoformat(t.replace("Z", "+00:00"))
    since = max(at(sys.argv[1]), at(record["utc"])).isoformat()
    listing = out("make", "--no-print-directory", "designate")
    inside = set(re.findall(r"^designate:   (\S+ \S+) \(", listing, re.M))
    lesser = len(re.findall(r"a new bug, its severity (?:minor|theoretical)", listing))
    marked = sum(why == "a new bug" for why in record["marks"].values())
    log = out("git", "log", "staging", "--since=" + since, "--diff-filter=A", "--no-renames", "--format=", "--name-only", "--", "specs/open")
    for path in sorted(set(re.findall(r"^specs/open/.*/(?:S\d+|F\d+\.T\w+)\.md$", log, re.M))):
        shown = subprocess.run(["git", "show", "staging:" + path], capture_output=True, text=True).stdout
        task = path.rsplit("/", 1)[1][:-3]
        name = task[1:].replace(".", " ") if task[0] == "F" else "standalone " + task
        if re.search(r"^severity: critical", shown, re.M) and name not in inside:
            outside += 1
            print("outside:", name)
print("open critical bugs filed since and outside:", outside)
print("minor or theoretical bugs in as new bugs:", lesser)
print("new bugs written down:", marked)
