# Counts the hook suites red at a promotion that had passed on tools older than their guard's change, with no second run in between.
# Usage: late.py <start, as 2026-12-30T06:27:00Z>. Reads the lane's log and its attempts' logs; asks karo-guard which suites a change picks.
# A query costs by the suites it names (the roster of 69 some 20 s, 2027-01-01) and hardly by its paths, so only a red suite is asked about,
# six suites at once, and the promotion it passed in is found by halving those before it (S3721). Halving holds since a change in Rust picks
# a suite where any one of its paths does, whichever other suites are named.
import glob, json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

start = sys.argv[1]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True)
R = git("rev-parse", "--show-toplevel").stdout.strip()
LANE = git("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip() + "/karo-lane/"
suite = lambda s: re.sub(r"\.sh\.\d+$", ".sh", s)
roster = sorted({re.sub(r"(\.\d+)?\.sh$", ".sh", os.path.basename(f))[5:] for f in glob.glob(R + "/tests/hooks/test-*.sh")})


def picks(paths, s):
    with tempfile.NamedTemporaryFile("w") as f:
        f.write("\n".join(paths) + "\n")
        f.flush()
        o = subprocess.run([R + "/scripts/hooks/karo-guard.sh", "deps", "--own", f.name, s], cwd=R, capture_output=True, text=True)
    if o.returncode:
        sys.exit("late.py: karo-guard deps --own failed: " + o.stderr)
    return s in o.stdout.split()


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

seen, read = set(), []
for d in runs:
    log = LANE + "attempts/" + d["id"] + ".log"
    if d["id"] in seen or not os.path.exists(log):
        continue
    seen.add(d["id"])
    text = open(log, errors="replace").read()
    if "hooks-changed" not in text:
        continue
    red = {suite(s) for m in re.findall(r"hooks-test FAILED: ([^\x1b\n]*)", text) for s in m.split()}
    again = {s for m in re.findall(r"^hooks-test: run again, [^:]*: (.*)$", text, re.M) for s in m.split()}
    names = git("diff", "--name-only", "--no-renames", develop[d["id"]] + "..." + d["snapshot"]).stdout.split("\n")
    read.append((d["id"], red, again, {n for n in names if n.startswith("rust/")}))


# the last promotion before the one at `at` in which `s`, red there, passed on older tools; none where it was red or run again since
def passed(at, s):
    low = next((i + (s in read[i][1]) for i in range(at - 1, -1, -1) if s in read[i][1] | read[i][2]), 0)
    asked = lambda a, b: (paths := set().union(*(r[3] for r in read[a:b]))) and picks(sorted(paths), s)
    if not asked(low, at):
        return None
    while at - low > 1:
        half = (low + at) // 2
        low, at = (half, at) if asked(half, at) else (low, half)
    return read[low][0]


cases = [(at, s) for at, r in enumerate(read) for s in sorted((r[1] - r[2]) & set(roster))]
with ThreadPoolExecutor(6) as side:
    found = list(side.map(lambda c: passed(*c), cases))
late = [(read[at][0], s, "passed on older tools in " + p) for (at, s), p in zip(cases, found) if p]
for x in late:
    print(*x)
print("suites red late:", len(late))
print("promotions that ran a suite again:", sum(bool(r[2]) for r in read), "of", len(read))
