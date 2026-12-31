# Counts the guard suites a promotion runs, those owed a second run among them, by replaying promotion's pick, and the red suites it would miss.
# Usage: replay.py <start, as 2026-12-31T03:15:00Z> [<end>, else now] [<a karo-guard binary>]. The binary is this tree's guard where none is named;
# one of before 535 T02 passes over KARO_OWN_RUST and so gives the figure of before it. The promotions of the 16 hours before the start are
# replayed too, uncounted, so that what they left owed is known. An owed suite runs at the first promotion whose develop holds the change:
# the tools are taken to be develop's newest, as the logs do not say. A red suite not picked is no miss where its owed run fell due at an
# earlier promotion since it last passed, with no change of its guard's Rust reaching develop in between: it is listed as found sooner, with that promotion. Every promotion is taken to run on older tools, as the logs of all green ones say.
import datetime, json, os, re, shutil, subprocess, sys, tarfile, tempfile
import concurrent.futures as cf

start, end = (sys.argv[1:3] + ["9999"])[:2]
warm = (datetime.datetime.fromisoformat(start.replace("Z", "")) - datetime.timedelta(hours=16)).strftime("%Y-%m-%dT%H:%M:%SZ")
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True)
R = git("rev-parse", "--show-toplevel").stdout.strip()
LANE = git("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip() + "/karo-lane/"
GUARD = sys.argv[3] if len(sys.argv) > 3 else subprocess.run(
    [R + "/scripts/hooks/karo-guard.sh"], env={**os.environ, "KARO_GUARD_PRINT_FRESH": "1"}, stdin=subprocess.DEVNULL, capture_output=True, text=True).stdout.strip()
KEPT = "/ext/builds/scratch/replay-trees/"
suite = lambda s: re.sub(r"\.sh\.\d+$", ".sh", s)


def tree(commit):
    at = KEPT + commit
    if not os.path.isdir(at):
        part = tempfile.mkdtemp(prefix=commit + ".", dir=KEPT)
        names = [n for n in ("scripts", "tests", "Makefile", "rust/guard", ".tooling", ".settings") if git("ls-tree", commit, n).stdout]
        p = subprocess.Popen(["git", "archive", commit, *names], stdout=subprocess.PIPE)
        with tarfile.open(fileobj=p.stdout, mode="r|") as t:
            t.extractall(part, filter="tar")
        try:
            os.rename(part, at)
        except OSError:  # another asker was sooner
            shutil.rmtree(part)
    return at


def picked(at, paths, **env):
    roster = sorted({re.sub(r"(\.\d+)?\.sh$", ".sh", f)[5:] for f in os.listdir(at + "/tests/hooks") if re.match(r"test-.*\.sh$", f)})
    with tempfile.NamedTemporaryFile("w") as f:
        f.write("\n".join(paths) + "\n")
        f.flush()
        o = subprocess.run([GUARD, "deps", "--own", f.name, *roster], cwd=at, env={**os.environ, "KARO_GUARD_TREE": at, **env}, capture_output=True, text=True)
    if o.returncode:
        sys.exit("replay.py: karo-guard deps --own failed: " + o.stderr)
    return set(o.stdout.split())


os.makedirs(KEPT, exist_ok=True)
develop, runs = {}, []
for line in open(LANE + "lane.jsonl"):
    if '"tier"' not in line:
        continue
    d = json.loads(line)
    if d.get("tier") != "check":
        continue
    if d["event"] == "snapshot":
        develop[d["id"]] = d["develop"]
    elif d["event"] == "run" and "prefix" not in d and warm <= d["utc"] <= end and d["id"] in develop:
        text = open(d["attempt"], errors="replace").read() if os.path.exists(d["attempt"]) else ""
        ran = {suite(s) for m in re.findall(r"^hooks-test: ran (.*)$", text, re.M) for s in re.findall(r"(\S+) [\d.]+s", m)}
        red = {suite(s) for m in re.findall(r"hooks-test FAILED: ([^\x1b\n]*)", text) for s in m.split() if ".sh" in s}
        if ran | red:
            runs.append((d, ran, red))
        elif any(c["target"] == "hooks-changed" for c in d.get("checks", [])):  # its log is gone or names none: read for what it left owed, uncounted
            runs.append((d, None, set()))


def judged(d):
    at = tree(d["snapshot"])
    base = git("merge-base", develop[d["id"]], d["snapshot"]).stdout.strip()
    changed = [p for p in git("diff", "--name-only", "--no-renames", base, d["snapshot"]).stdout.split("\n") if p]
    rust = [p for p in changed if p.startswith("rust/")]
    return picked(at, changed, KARO_OWN_RUST="text"), picked(at, rust) if rust else set()


with cf.ThreadPoolExecutor(8) as pool:
    picks = list(pool.map(lambda r: judged(r[0]), runs))
owed, due, sooner, missed, sums, n, green, real, logs_off = {}, {}, [], [], [0, 0, 0], 0, 0, 0, 0
for (d, ran, red), (own, rust) in zip(runs, picks):
    held = {c for c in set().union(*owed.values()) if git("merge-base", "--is-ancestor", c, develop[d["id"]]).returncode == 0} if owed else set()
    again = {s for s, cs in owed.items() if cs & held}
    now = own | again
    gone, ran = ran is None, ran or set()
    for s in ran - red:
        due.pop(s, None)
    for s in again - ran - red:
        due[s] = d["id"]
    for s in now - red:
        owed[s] = owed.get(s, set()) - held
    for s in rust - (now & red):  # it ran and passed, or was put off
        owed.setdefault(s, set()).add(d["snapshot"])
    if gone or d["utc"] < start:
        continue
    n += 1
    logs_off += "hooks-test: put off until the tools hold" in open(d["attempt"], errors="replace").read()
    for i, k in enumerate((own, again - own, now)):
        sums[i] += len(k)
    if ran and not red:
        green, real = green + 1, real + len(ran)
    for s in sorted(red - now):
        since = git("diff", "--name-only", "--no-renames", develop[due[s]], develop[d["id"]], "--", "rust").stdout.split("\n") if s in due else []
        if s in due and s not in picked(tree(d["snapshot"]), since):
            sooner.append((d["id"], s, due[s]))
        else:
            missed.append((d["id"], s))
    print(d["id"], d.get("repair") or "-", d["utc"], "own files %d, owed besides %d, put off %d; its log: %s" % (
        len(own), len(again - own), len(rust - now), ("red: " + " ".join(sorted(red))) if red else "ran %d" % len(ran)))
k = max(n, 1)
print("\npromotions: %d; the pick takes %.1f by own files, %.1f owed besides, together %.1f" % (n, *(s / k for s in sums)))
print("promotions whose log puts a suite off: %d" % logs_off)
print("green promotions by their logs: %d; one ran %.1f suites" % (green, real / max(green, 1)))
print("suites red and not picked: %d%s" % (len(missed), "".join("\n  %s %s" % m for m in missed)))
print("found sooner: %d%s" % (len(sooner), "".join("\n  %s %s, due in %s" % m for m in sooner)))
