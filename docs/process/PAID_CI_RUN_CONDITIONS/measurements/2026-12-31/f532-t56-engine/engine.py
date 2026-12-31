# The three figures of 532 T56's looks: python3 engine.py <start, ISO UTC>. On develop: how many files of code, by build.toml, the list of what
# owes the full gate leaves out; and of the commits since the start, how many owe it only since code is asked of the settings, and how many
# owe it at all. Reads git and `karo-gate delta engine-paths`, writes nothing.
import os
import subprocess
import sys
import tomllib

ROOT = os.path.abspath(__file__).split("/docs/process/")[0]


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True, check=True).stdout


def engine(paths):
    cmd = [f"{ROOT}/scripts/gates/karo-gate.sh", "delta", "engine-paths"]
    said = subprocess.run(cmd, input="\n".join(paths) + "\n", capture_output=True, text=True, check=True, cwd=ROOT)
    return set(said.stdout.splitlines())


def fits(line, path):
    if line.endswith("/"):
        return path.startswith(line)
    name = path.rsplit("/", 1)[-1]
    return name == line or line.startswith(".") and name.endswith(line)


kinds = tomllib.loads(git("show", "develop:.settings/project/build.toml"))["kinds"]


def is_code(path):
    return not any(o.endswith("/") and fits(o, path) for o in kinds["other"]) and any(fits(c, path) for c in kinds["code"])


def before(path):
    # what the list named by hand of code until this task
    return path.startswith("rust/") and path.endswith((".rs", "Cargo.toml", "Cargo.lock"))


files = [f for f in git("ls-tree", "-r", "-z", "--name-only", "develop").split("\0") if f]
code = [f for f in files if is_code(f)]
listed = engine(code)
left = [f for f in code if f not in listed]
print(f"code the gate's list leaves out: {len(left)} of {len(code)}  {left[:5]}")
commits = [c.split("\n") for c in git("log", "--no-merges", f"--since={sys.argv[1]}", "--format=%x01", "--name-only", "develop").split("\x01")]
commits = [[f for f in c if f] for c in commits]
owes = engine(sorted({f for c in commits for f in c}))
code_owed = {f for f in owes if is_code(f) or f.endswith(("Cargo.toml", "Cargo.lock", ".cargo/config.toml"))}
new = [c for c in commits if any(f in owes for f in c) and not any(before(f) or f in owes - code_owed for f in c)]
print(f"commits newly gated: {len(new)}  {[c[:3] for c in new[:5]]}")
print(f"commits gated: {sum(any(f in owes for f in c) for c in commits)}")
