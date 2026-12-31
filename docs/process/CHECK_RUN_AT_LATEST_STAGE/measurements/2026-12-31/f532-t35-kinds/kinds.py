# The three figures of 532 T35's looks: python3 kinds.py <start, ISO UTC>. On develop: how many files no line of build.toml knows, or are
# code in no package; how many lines `other` gained since the start, each a refusal of what was no code; how many commits held code since.
# Reads git, writes nothing.
import os
import subprocess
import sys
import tomllib

ROOT = os.path.abspath(__file__).split("/docs/process/")[0]
FILE = ".settings/project/build.toml"


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True, check=True).stdout


def build(rev):
    return tomllib.loads(git("show", f"{rev}:{FILE}"))


def fits(line, path):
    if line.endswith("/"):
        return path.startswith(line)
    name = path.rsplit("/", 1)[-1]
    return name == line or line.startswith(".") and name.endswith(line)


START = sys.argv[1]
now = build("develop")
code, other = now["kinds"]["code"], now["kinds"]["other"]
files = [f for f in git("ls-tree", "-r", "-z", "--name-only", "develop").split("\0") if f]
marker = now["package"]["marker"]
packages = {os.path.dirname(f) for f in files if os.path.basename(f) == marker and now["package"]["line"] in git("show", f"develop:{f}")}


def is_code(path):
    return not any(o.endswith("/") and fits(o, path) for o in other) and any(fits(c, path) for c in code)


def loose(path):
    if is_code(path):
        return not any(path.startswith(p + "/") for p in packages)
    return not any(fits(o, path) for o in other)


bad = [f for f in files if loose(f)]
print(f"files nothing would test: {len(bad)}  {bad[:5]}")
before = git("rev-list", "-1", f"--before={START}", "develop").strip()
try:
    gained = set(other) - set(build(before)["kinds"]["other"])
except subprocess.CalledProcessError:
    gained = set()
print(f"lines other gained: {len(gained)}  {sorted(gained)}")
held = 0
for commit in git("log", "--no-merges", f"--since={START}", "--format=%x01", "--name-only", "develop").split("\x01"):
    held += any(is_code(f) for f in commit.split("\n") if f)
print(f"commits with code: {held}")
