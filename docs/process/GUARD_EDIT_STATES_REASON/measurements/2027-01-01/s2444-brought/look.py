# PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after
# Finds, since a time, how many tellings of guard files after a script, outside the builders' trees, named a file that staging or develop
# held as the tree did, or a switch set with its why; and the other commits on staging that changed a guard file unsaid. Writes nothing.
#   python3 -I look.py <since, ISO UTC>
# What a file held at the telling is not in the log. It is read as the tree's own commit next after it holds it (its reflog), and the
# branches as their reflogs have them at the telling. Where the tree's reflog does not reach back so far, a file counts that a commit of
# staging changed in the 30 minutes before. A telling is BLAMED where every file it names was so.
# PASSED: the rows the look leaves where it passes such a file (S2444).
# OTHERS: commits on staging that no `make builder-done`, `make tiers` or revert of the lane made and that change a guard's source, a
# launcher of the hooks or a list of guards, with no reason.
import glob
import json
import os
import re
import subprocess
import sys
import tarfile
from datetime import datetime

HOME = os.path.expanduser("~/.claude/guard-log/")
BUILDERS = re.compile(r"/\.worktrees/(?:b|light)\d+(?:/|$)")
PLACED = re.compile(r"^/(?:karo|diagram)(/\.worktrees/[^/]+)?/(.+)$")
HELD = re.compile(r"^(rust/guard/(?:[a-z_]+/){0,2}(?:src/.+|Cargo\.toml)|scripts/hooks/karo-[^/]*|\.claude/settings\.json|\.settings/project/guards\.toml)$")
TEST = re.compile(r"(/tests\.rs|/tests/[^ ]*)$")
BY_TOOL = re.compile(r"\nLedger-rows: written by the hand-in|^(?:chore: tiers|eject:|file-staged:|lint:)")


def git(*args, tree="."):
    return subprocess.run(["git", "-C", tree, *args], capture_output=True, text=True).stdout


def stamp(utc):
    return int(datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp())


def log_rows(since):
    for day in sorted(glob.glob(HOME + "archive/*.tar.gz")):
        if os.path.basename(day)[:10] >= since[:10]:
            with tarfile.open(day) as t:
                for m in t:
                    if m.isfile() and m.name.endswith(".json"):
                        yield t.extractfile(m).read()
    for f in glob.glob(HOME + "20*.json"):
        with open(f, "rb") as h:
            yield h.read()


def reflog(ref, tree):
    out = git("log", "-g", "--date=unix", "--format=%H %gd", ref, "--", tree=tree)
    return sorted((int(t), s) for s, t in re.findall(r"^(\w+) \S*@\{(\d+)\}", out, re.M))


def tip(branch, log, at):
    before = [s for t, s in log if t <= at]
    return before[-1] if before else git("rev-list", "-1", "--first-parent", f"--before={at}", branch).strip()


def whole(row):
    # the log cuts the list at 200 characters: the last name, where cut, is left out
    d = row["detail"]
    names = d.split()
    return names[:-1] if len(d) >= 200 and len(names) > 1 else names


def main(since):
    branches = {b: reflog(f"refs/heads/{b}", ".") for b in ("staging", "develop")}
    trees = {}
    told, blamed = 0, 0
    rows, passed = [], 0
    for raw in log_rows(since):
        if b'"written-elsewhere"' in raw:
            one = json.loads(raw)
            passed += one.get("guard") == "guard-file" and one.get("utc", "") >= since
        if b'"script-write"' not in raw:
            continue
        j = json.loads(raw)
        if j.get("utc", "") >= since and j.get("guard") == "guard-file" and j.get("rule") == "script-write":
            rows.append(j)
    for j in sorted(rows, key=lambda j: j["utc"]):
        files = [f for f in whole(j) if not BUILDERS.search(f)]
        if not files:
            continue
        told += 1
        at = stamp(j["utc"])
        bare = []
        for f in files:
            spot, path = PLACED.match(f).groups()
            tree = "/karo" + (spot or "")
            if tree not in trees:
                trees[tree] = reflog("HEAD", tree) if os.path.isdir(tree) else []
            path = path.replace("scripts/hooks/l7r-", "scripts/hooks/karo-")
            after = [s for t, s in trees[tree] if t >= at]
            heads = ([s for t, s in trees[tree] if t <= at][-1:]) + after[:1]
            held = {git("rev-parse", "-q", "--verify", f"{s}:{path}") for s in heads}
            tips = {git("rev-parse", "-q", "--verify", f"{tip(b, log, at)}:{path}") for b, log in branches.items()}
            early = not trees[tree] or trees[tree][0][0] > at
            if early and git("rev-list", "-1", f"--since={at - 1800}", f"--until={at}", "staging", "--", path, path.replace("karo-", "l7r-")):
                continue
            if not (held & tips) and not path.endswith("switches.toml"):
                bare.append(path)
        blamed += not bare
        print(f"{j['utc']} {'its own' if bare else 'blamed '} {len(files)} {(bare or files)[0]}")
    out = git("log", "staging", "--full-history", "--no-merges", "--no-renames", f"--since={since}", "--name-only", "--format=%x01%h%x02%B%x02")
    others, unsaid = 0, []
    for one in out.split("\x01")[1:]:
        sha, said, names = one.split("\x02")
        if not BY_TOOL.search(said) and any(HELD.match(f) and not TEST.search(f) for f in names.split("\n")):
            others += 1
            if not re.search(r"GUARD_EDIT_OK: *\S", said):
                unsaid.append(f"  {sha} {said.splitlines()[0][:90]}")
    print(f"TOLD OUTSIDE BUILDERS' TREES {told}, BLAMED {blamed}")
    print(f"PASSED {passed}")
    print(f"OTHERS {others}, UNSAID {len(unsaid)}")
    print("\n".join(unsaid))


main(sys.argv[1])
