# Counts the lines of code that stand in binaries and under tests/, which no coverage report holds, at a commit (HEAD where none is named).
import re
import subprocess
import sys


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


at = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
files = git("ls-tree", "-r", "--name-only", at, "--", "rust").splitlines()
binary = re.compile(r"(^|/)src/(main\.rs|bin/[^/]+\.rs|bin/[^/]+/main\.rs)$")
mains = [f for f in files if binary.search(f)]
tests = [f for f in files if f.endswith(".rs") and "/tests/" in f and "/src/" not in f]


def code(path):
    lines = (line.strip() for line in git("show", f"{at}:{path}").splitlines())
    return sum(1 for line in lines if line and not line.startswith("//"))


sizes = {f: code(f) for f in mains + tests}
print(f"uncounted lines {sum(sizes.values())}")
print(f"binaries that stand {len(mains)}")
print(f"binaries past 40 lines {sum(sizes[f] > 40 for f in mains)}")
print(f"files under tests/ {len(tests)}")
