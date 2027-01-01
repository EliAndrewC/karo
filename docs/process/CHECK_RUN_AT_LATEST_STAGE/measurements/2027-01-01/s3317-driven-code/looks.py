# Counts the suites red at a promotion for code of another hook that an earlier promotion had taken without running them, what a promotion runs, and how often
# the rule of S3317 chose a suite. Usage: looks.py <start, as 2026-12-31T03:15:00Z> [<end>, else now] [<a karo-guard binary>, else this tree's].
# The five suites that start other hooks' code are looked at. Of each red: the promotions since the suite last ran whose Rust the pick names for it. It is late where a
# promotion that had such a change on its develop did not run the suite either. Names are read of this tree as it stands, not of the promotion's.
import json, os, re, subprocess, sys, tempfile

start, end = (sys.argv[1:3] + ["9999"])[:2]
SUITES = ["guard-log.sh", "plan-gate.sh", "review-gate.sh", "land-tooling.sh", "sync-with-main.sh"]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True)
R = git("rev-parse", "--show-toplevel").stdout.strip()
LANE = git("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip() + "/karo-lane/"
GUARD = sys.argv[3] if len(sys.argv) > 3 else subprocess.run(
    [R + "/scripts/hooks/karo-guard.sh"], env={**os.environ, "KARO_GUARD_PRINT_FRESH": "1"}, stdin=subprocess.DEVNULL, capture_output=True, text=True).stdout.strip()


def names(d, suite):  # the promotion's change in Rust chooses the suite
    base = git("merge-base", d["develop"], d["snapshot"]).stdout.strip()
    rust = git("diff", "--name-only", "--no-renames", base, d["snapshot"], "--", "rust").stdout
    if not rust:
        return False
    with tempfile.NamedTemporaryFile("w") as f:
        f.write(rust)
        f.flush()
        o = subprocess.run([GUARD, "deps", "--own", f.name, suite], cwd=R, env={**os.environ, "KARO_GUARD_TREE": R}, capture_output=True, text=True)
    if o.returncode:
        sys.exit("looks.py: karo-guard deps --own failed: " + o.stderr)
    return bool(o.stdout.strip())


develop, runs = {}, []
for line in open(LANE + "lane.jsonl"):
    if '"tier"' not in line:
        continue
    d = json.loads(line)
    if d.get("tier") != "check":
        continue
    if d["event"] == "snapshot":
        develop[d["id"]] = d["develop"]
    elif d["event"] == "run" and "prefix" not in d and d["utc"] <= end and d["id"] in develop and os.path.exists(d["attempt"]):
        text = open(d["attempt"], errors="replace").read()
        whole = lambda found: {re.sub(r"\.sh\.\d+$", ".sh", s) for m in found for s in re.findall(r"[\w-]+\.sh(?:\.\d+)?", m)}
        d.update(develop=develop[d["id"]], ran=whole(re.findall(r"^hooks-test: ran (.*)$", text, re.M)), red=whole(re.findall(r"hooks-test FAILED: ([^\x1b\n]*)", text)),
                 put=whole(re.findall(r"^hooks-test: put off [^:]*: (.*)$", text, re.M)))
        runs.append(d)

late, counted, green, put = [], 0, [], 0
for i, d in enumerate(runs):
    if d["utc"] < start:
        continue
    counted += 1
    put += bool(d["put"] & set(SUITES))
    if d["ran"] and not d["red"]:
        green.append(len(d["ran"]))
    for s in SUITES:
        if s not in d["red"] or d.get("repair"):
            continue
        since = []
        for e in reversed(runs[:i]):
            if s in e["ran"] | e["red"]:
                break
            since.append(e)
        took = next((e for e in reversed(since) if names(e, s)), None)
        if took and any(e["utc"] > took["utc"] and not git("merge-base", "--is-ancestor", took["snapshot"], e["develop"]).returncode for e in since):
            late.append((d["id"], s, took["id"]))
print("promotions: %d" % counted)
print("suites red late for code they start: %d%s" % (len(late), "".join("\n  %s %s, changed in %s" % l for l in late)))
print("mean suites of a green promotion: %.1f" % (sum(green) / max(len(green), 1)))
print("promotions that put off a suite that starts other hooks' code: %d" % put)
