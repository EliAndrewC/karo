#!/usr/bin/env python3
# Of the looks kept since <start>, counts the trial runs that make pace told and those it left uncounted, by a reading of the build logs of its own.
# trials.py <start, ISO UTC> [<until>], from a clone: a run counts here where `make rust-test ONLY=` was built for a file under rust/ that no commit of staging
# ever held; make pace asks besides that ONLY names that file's module, and counts further runs of the same words too, so a few may be left uncounted rightly.
import glob, json, os, re, subprocess, sys

start, until = sys.argv[1], (sys.argv[2:] or ["9"])[0]


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, check=True).stdout.splitlines()


common = os.path.abspath(git("rev-parse", "--git-common-dir")[0])
held = set(git("ls-tree", "-r", "--name-only", "staging", "--", "rust"))
held |= set(git("log", "staging", "--since=14 days ago", "--name-only", "--format=", "--", "rust"))
told = {}
for line in open(common + "/karo-lane/pace.jsonl"):
    row = json.loads(line)
    if "tasks" in row and start <= row["utc"] < until:
        for t in row["tasks"]:
            told[t["task"]] = told.get(t["task"], 0) + t["figures"].get("trial-runs", 0)
runs = {}
for log in glob.glob(common + "/karo-events/*.jsonl"):
    name = os.path.basename(log)
    for line in open(log, errors="replace"):
        if '"make":"rust-test"' not in line or '"units"' not in line and '"only"' not in line:
            continue
        r = json.loads(line)
        feature = "standalone" if name.startswith("standalone") else name.split("-")[0]
        key = f"{feature} {r.get('task')}"
        if key not in told:
            continue
        seen = runs.setdefault(key, {}).setdefault(r.get("run"), [False, False])
        seen[0] |= r["step"] == "test" and bool((r.get("only") or "").strip())
        for u in r.get("units", []):
            m = re.match("file " + re.escape(r["clone"]) + "/(.*)", u.get("why") or "")
            path = os.path.normpath(m[1]) if m else ""
            seen[1] |= path.startswith("rust/") and path not in held
left = 0
for key, of in sorted(runs.items()):
    found = sum(named and gone for named, gone in of.values())
    if found or told[key]:
        print(f"{key}: {found} runs for a file never committed, make pace told {told[key]:.0f}")
    left += max(0, found - told[key])
print(f"UNCOUNTED {left:.0f}")
print(f"TOLD {sum(told.values()):.0f}")
