# How many crates more each promotion tests where the named crates are tested whenever code of a crate they build on changed, those its log shows tested whole already left out: python3 -I added.py <from utc> <crate> ...
import collections
import json
import os
import re
import statistics
import subprocess
import sys

COMMON = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()


def git(*args):
    return subprocess.run(["git", "-C", COMMON, *args], capture_output=True, text=True, errors="replace").stdout


BLOBS = subprocess.Popen(["git", "-C", COMMON, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)


def blob(name):
    BLOBS.stdin.write((name + "\n").encode())
    BLOBS.stdin.flush()
    head = BLOBS.stdout.readline().split()
    if len(head) < 3 or head[-1] == b"missing":
        return ""
    return BLOBS.stdout.read(int(head[2]) + 1).decode(errors="replace")


def code(rev, path):
    lines = (line.strip() for line in blob(f"{rev}:{path}").split("\n"))
    return [line for line in lines if line and not line.startswith("//")]


DRIVERS = ["rust/gate/crates/" + name for name in sys.argv[2:]]
added, already, per, seconds = collections.Counter(), collections.Counter(), [], collections.defaultdict(list)
seen = set()
for line in open(os.path.join(COMMON, "karo-lane/lane.jsonl")):
    row = json.loads(line)
    if row["utc"] < sys.argv[1] or row.get("event") != "snapshot" or row.get("tier") != "check" or row["snapshot"] in seen:
        continue
    try:
        log = open(os.path.join(COMMON, "karo-lane/attempts", row["id"] + ".log"), errors="replace").read()
    except OSError:
        continue
    if "rust-checks: test RUST_OWN=" not in log:
        continue
    snap = row["snapshot"]
    seen.add(snap)
    base = git("merge-base", row["develop"], snap).strip()
    manifests = [p[:-11] for p in git("ls-tree", "-r", "--name-only", snap, "rust").split("\n") if p.endswith("/Cargo.toml") and p != "rust/Cargo.toml"]
    changed = set()
    for path in git("diff", "--name-only", "--no-renames", base, snap, "--", "rust").split("\n"):
        if not path.endswith(".rs") or "/src/" not in path or "tests" in re.split(r"[/.]", path.split("/src/", 1)[1]):
            continue
        if code(base, path) != code(snap, path):
            changed.add(max((c for c in manifests if path.startswith(c + "/")), key=len, default=None))
    more = 0
    for crate in DRIVERS:
        below, todo = set(), [crate]
        while todo:
            at = todo.pop()
            for path in re.findall(r'path\s*=\s*"([^"]+)"', blob(f"{snap}:{at}/Cargo.toml")):
                up = os.path.normpath(os.path.join(at, path))
                if up in manifests and up not in below:
                    below.add(up)
                    todo.append(up)
        read_alone = f"test on {crate}: only files its tests read moved" in log
        took = re.search(rf"test on {crate}: test result: .*finished in ([0-9.]+)s", log)
        if took and not read_alone:
            seconds[crate].append(float(took[1]))
            already[crate] += 1
        elif (below - {crate}) & changed:
            added[crate] += 1
            more += 1
    per.append(more)
print("promotions", len(per), "- with a crate more", sum(1 for n in per if n), "- crates more a promotion, mean", round(statistics.mean(per), 2) if per else 0)
for crate in DRIVERS:
    took = round(statistics.median(seconds[crate]), 1) if seconds[crate] else "none"
    print(f"{crate}: tested whole already {already[crate]}, added {added[crate]}, its tests' seconds at the median {took}")
