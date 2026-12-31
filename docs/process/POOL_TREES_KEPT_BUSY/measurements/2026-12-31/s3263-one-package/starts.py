# The three figures of S3263's looks: python3 starts.py <start, ISO UTC>. Of the builders' starts since then (the `take` lines of
# builder-pool.log): how many took a task whose file says it touches a package that a task then in a tree touches too, how many touch code on
# develop that stands in no package, and how many touch a package at all. Packages and code are read from build.toml on develop; a lane repair and a
# blocking or detection task, which the rule holds for nothing, are left out. Writes nothing.
import json
import os
import re
import subprocess
import sys
import tomllib

ROOT = os.path.abspath(__file__).split("/docs/process/")[0]


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True, check=True).stdout


build = tomllib.loads(git("show", "develop:.settings/project/build.toml"))
kinds, marker, line = build["kinds"], build["package"]["marker"], build["package"].get("line", "")
files = [f for f in git("ls-tree", "-r", "-z", "--name-only", "develop").split("\0") if f]


def fits(said, path):
    name = path.rsplit("/", 1)[-1]
    return path.startswith(said) if said.endswith("/") else name == said or said.startswith(".") and name.endswith(said)


def is_code(path):
    return not any(o.endswith("/") and fits(o, path) for o in kinds["other"]) and any(fits(c, path) for c in kinds["code"])


there = set(files)
markers = [f for f in files if f.rsplit("/", 1)[-1] == marker]
packages = {os.path.dirname(f) for f in markers if not line or line in map(str.strip, git("show", f"develop:{f}").splitlines())}
tasks = {re.sub(r"^F", "", os.path.basename(f)[:-3]): f for f in files if re.search(r"/(S\d+|F\d+\.T\d+)\.md$", f)}


def above(path):
    while path:
        path = os.path.dirname(path)
        if path in packages:
            return path or "."
    return None


kept = {}


def touched(task):
    # the packages that the task's file says it touches, and its code in none
    if task not in kept:
        head = git("show", f"develop:{tasks[task]}").split("\n---", 1)[0] if task in tasks else ""
        field = lambda name: (re.search(rf"^{name}: (.*)$", head, re.M) or [0, ""])[1]
        free = re.search("blocking|detection", " ".join(map(field, ("type", "kind", "labels"))), re.I)
        paths = [] if free else [p.strip("/") for p in re.split(r"[,\s]+", field("touches")) if p]
        code = [p for p in paths if is_code(p)]
        kept[task] = {above(p) for p in code if above(p)} | packages & set(paths), [p for p in code if p in there and not above(p)]
    return kept[task]


common = os.path.join(ROOT, git("rev-parse", "--git-common-dir").strip())
held, shared, loose, used = {}, [], [], 0
for text in open(f"{common}/builder-pool.log"):
    try:
        row = json.loads(text)
    except ValueError:  # its first lines, of the pool's early days
        continue
    tree = row.get("tree")
    if row["event"] == "release":
        held.pop(tree, None)
    if row["event"] != "take" or not tree:
        continue
    key, _, ids = row["detail"].partition(" ")
    mine = [i if key == "standalone" else f"{key}.{i}" for i in re.findall(r"[ST]\d+", ids)]
    if row["utc"] >= sys.argv[1]:
        packs = set().union(*(touched(t)[0] for t in mine))
        used += bool(packs)
        loose += [p for t in mine for p in touched(t)[1]]
        beside = [o for at, others in held.items() if at != tree for o in others if o not in mine and touched(o)[0] & packs]
        shared += [(row["utc"], mine, beside)] if beside else []
    held[tree] = mine
print(f"starts beside a task on the same package: {len(shared)}  {shared[:5]}")
print(f"code touched that stands in no package: {len(loose)}  {loose[:5]}")
print(f"starts that touch a package: {used}")
