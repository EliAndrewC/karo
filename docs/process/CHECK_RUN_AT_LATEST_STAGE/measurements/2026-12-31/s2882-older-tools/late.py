# Counts the hook suites red at a promotion that had passed on tools older than their guard's change, with no second run in between.
# Usage: late.py <start, as 2026-12-30T06:27:00Z>. Reads the lane's log and its attempts' logs; asks karo-guard which suites a change picks.
import glob, json, os, re, subprocess, sys, tempfile

start = sys.argv[1]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True)
R = git("rev-parse", "--show-toplevel").stdout.strip()
LANE = git("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip() + "/karo-lane/"
suite = lambda s: re.sub(r"\.sh\.\d+$", ".sh", s)
roster = sorted({re.sub(r"(\.\d+)?\.sh$", ".sh", os.path.basename(f))[5:] for f in glob.glob(R + "/tests/hooks/test-*.sh")})


def picked(paths):
    with tempfile.NamedTemporaryFile("w") as f:
        f.write("\n".join(paths) + "\n")
        f.flush()
        o = subprocess.run([R + "/scripts/hooks/karo-guard.sh", "deps", "--own", f.name, *roster], cwd=R, capture_output=True, text=True)
    if o.returncode:
        sys.exit("late.py: karo-guard deps --own failed: " + o.stderr)
    return set(o.stdout.split())


develop, runs = {}, []
for line in open(LANE + "lane.jsonl"):
    if '"tier"' not in line:
        continue
    d = json.loads(line)
    if d.get("utc", "") < start or d.get("tier") != "check":
        continue
    if d["event"] == "snapshot":
        develop[d["id"]] = d["develop"]
    elif d["event"] == "run" and "prefix" not in d and d["id"] in develop:
        runs.append(d)

owed, seen, late, promotions, again_runs = {}, set(), [], 0, 0
for d in runs:
    log = LANE + "attempts/" + d["id"] + ".log"
    if d["id"] in seen or not os.path.exists(log):
        continue
    seen.add(d["id"])
    text = open(log, errors="replace").read()
    if "hooks-changed" not in text:
        continue
    promotions += 1
    red = {suite(s) for m in re.findall(r"hooks-test FAILED: ([^\x1b\n]*)", text) for s in m.split()}
    again = {s for m in re.findall(r"^hooks-test: run again, [^:]*: (.*)$", text, re.M) for s in m.split()}
    again_runs += bool(again)
    for s in sorted(red - again):
        if s in owed:
            late.append((d["id"], s, "passed on older tools in " + owed.pop(s)))
    for s in again:
        owed.pop(s, None)
    names = git("diff", "--name-only", "--no-renames", develop[d["id"]] + "..." + d["snapshot"]).stdout.split("\n")
    rust = [n for n in names if n.startswith("rust/")]
    for s in (picked(rust) - red) if rust else ():
        owed[s] = d["id"]
for x in late:
    print(*x)
print("suites red late:", len(late))
print("promotions that ran a suite again:", again_runs, "of", promotions)
