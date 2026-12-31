# Finds which changed file wakes each guard suite in a promotion, by replaying promotion's pick one changed file at a time.
# Usage: replay.py <start, as 2026-12-31T03:15:00Z> [<end>, else now] [<a karo-guard binary>]. Judges the promotions of that time that ran a
# suite, a repair's run among them; the binary is this tree's guard where none is named, so an older one gives the figure of before a change.
# It prints a line a promotion, and each suite that was red and is not picked: 41 runs in about 2 minutes. With REPLAY_TABLE=<file> it also asks
# the pick of each changed file alone (8 minutes): the files that wake the most, and in <file> a row for each group of suites the same files wake.
# A red run's log names its red suites alone, so `ran` counts only those there.
import collections, concurrent.futures as cf, json, os, re, subprocess, sys, tarfile, tempfile

start, end = (sys.argv[1:3] + ["9999"])[:2]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True).stdout
R = git("rev-parse", "--show-toplevel").strip()
LANE = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip() + "/karo-lane/"
GUARD = sys.argv[3] if len(sys.argv) > 3 else subprocess.run(
    [R + "/scripts/hooks/karo-guard.sh"], env={**os.environ, "KARO_GUARD_PRINT_FRESH": "1"}, stdin=subprocess.DEVNULL, capture_output=True, text=True).stdout.strip()
KEPT = "/ext/builds/scratch/replay-trees/"
suite = lambda s: re.sub(r"\.sh\.\d+$", ".sh", s)


def tree(commit):
    at = KEPT + commit
    if not os.path.isdir(at):
        os.makedirs(at + ".part", exist_ok=True)
        names = [n for n in ("scripts", "tests", "Makefile", "rust/guard", ".tooling", ".settings") if git("ls-tree", commit, n)]
        p = subprocess.Popen(["git", "archive", commit, *names], stdout=subprocess.PIPE)
        with tarfile.open(fileobj=p.stdout, mode="r|") as t:
            t.extractall(at + ".part", filter="tar")
        os.rename(at + ".part", at)
    return at


def picked(at, paths):
    roster = sorted({re.sub(r"(\.\d+)?\.sh$", ".sh", f)[5:] for f in os.listdir(at + "/tests/hooks") if re.match(r"test-.*\.sh$", f)})
    with tempfile.NamedTemporaryFile("w") as f:
        f.write("\n".join(paths) + "\n")
        f.flush()
        o = subprocess.run([GUARD, "deps", "--own", f.name, *roster], cwd=at, env={**os.environ, "KARO_GUARD_TREE": at}, capture_output=True, text=True)
    if o.returncode:
        sys.exit("replay.py: karo-guard deps --own failed: " + o.stderr)
    return set(o.stdout.split())


develop, runs = {}, []
for line in open(LANE + "lane.jsonl"):
    if '"tier"' not in line:
        continue
    d = json.loads(line)
    if d.get("tier") != "check":
        continue
    if d["event"] == "snapshot":
        develop[d["id"]] = d["develop"]
    elif d["event"] == "run" and "prefix" not in d and start <= d["utc"] <= end and d["id"] in develop and os.path.exists(d["attempt"]):
        text = open(d["attempt"], errors="replace").read()
        ran = {suite(s) for m in re.findall(r"^hooks-test: ran (.*)$", text, re.M) for s in re.findall(r"(\S+) [\d.]+s", m)}
        red = {suite(s) for m in re.findall(r"hooks-test FAILED: ([^\x1b\n]*)", text) for s in m.split() if ".sh" in s}  # the rest are checks
        again = {s for m in re.findall(r"^hooks-test: run again, [^:]*: (.*)$", text, re.M) for s in m.split()}
        if ran | red:
            runs.append((d, ran | red, red, again))

waking, table, missed, sums = collections.Counter(), [], [], collections.Counter()
alone, only = collections.Counter(), collections.Counter()


def judged(d):
    at = tree(d["snapshot"])
    base = git("merge-base", develop[d["id"]], d["snapshot"]).strip()
    changed = [p for p in git("diff", "--name-only", "--no-renames", base, d["snapshot"]).split("\n") if p]
    return at, changed, picked(at, changed)


with cf.ThreadPoolExecutor(8) as pool:
    wholes = list(pool.map(lambda r: judged(r[0]), runs))
for (d, ran, red, again), (at, changed, whole) in zip(runs, wholes):
    may = [p for p in changed if not p.startswith(("specs/", "docs/")) and os.environ.get("REPLAY_TABLE")]
    with cf.ThreadPoolExecutor(8) as pool:
        by = dict(zip(may, pool.map(lambda p: picked(at, [p]), may)))
    for s in sorted(ran | whole):
        files = [p for p in may if s in by[p]]
        route = "own" if files else "owed" if s in again else "neither"
        table.append((d["id"], d.get("repair") or "-", s, "ran" if s in ran else "not run", route + ("+owed" if files and s in again else ""), " ".join(files)))
        if len(files) == 1:
            only[files[0]] += 1
    for p, woke in by.items():
        waking[p] += len(woke)
        alone[p] += bool(woke)
    for s in sorted(red - whole - again):
        missed.append((d["id"], s))
    n = (len(ran), len(whole), len(again - whole), len(whole | again))
    sums.update(dict(zip(("ran", "own", "owed", "all"), n)))
    print(d["id"], d.get("repair") or "-", d["utc"], "ran %d, picked by own files %d, owed besides %d, together %d; red: %s" % (*n, " ".join(sorted(red)) or "none"))
if os.environ.get("REPLAY_TABLE"):
    groups = collections.defaultdict(list)
    for run, repair, s, _, route, files in table:
        groups[run, repair, route, files].append(s)
    with open(os.environ["REPLAY_TABLE"], "w") as f:
        f.write("promotion\trepair\troute\tfiles that wake them\tsuites\n" + "".join("\t".join((*k, " ".join(v))) + "\n" for k, v in groups.items()))
print("\nfiles by the suites they wake, over all promotions (suites, promotions, suites no other file wakes):")
for p, n in waking.most_common(40):
    if n:
        print("%5d %3d %4d  %s" % (n, alone[p], only[p], p))
k = max(len(runs), 1)
print("\npromotions: %d; a promotion ran %.1f suites; the pick takes %.1f by own files and %.1f with those owed" % (len(runs), sums["ran"] / k, sums["own"] / k, sums["all"] / k))
print("suites red and not picked: %d%s" % (len(missed), "".join("\n  %s %s" % m for m in missed)))
