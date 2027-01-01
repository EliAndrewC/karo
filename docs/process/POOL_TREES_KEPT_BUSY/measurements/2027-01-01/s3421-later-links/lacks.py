# prints, over the other listed projects that are ready: the tools' agent files and instructions that `develop` and `staging` both lack; and, since
# the time given, the links laid by a move of the running build, and the files of a project's own that such a commit changed
import subprocess
import sys
import tomllib
from pathlib import Path

start = sys.argv[1]
DIRS = [".claude/agents", "docs/instructions"]


def git(at, *args):
    return subprocess.run(["git", "-C", str(at), *args], capture_output=True, text=True, check=False).stdout


top = Path(git(".", "rev-parse", "--show-toplevel").strip())
listed = tomllib.loads((top / ".settings/project/projects.toml").read_text(encoding="utf-8"))
tools = Path.home() / ".cache/l7r-tools"
source = (tools / "running" if (tools / "running").exists() else tools / "good") / "source"
lacked, laid, changed = [], 0, 0
for name, row in listed["projects"].items():
    at = Path(row["path"])
    if name == listed["factory"] or not (at / ".git/builder-pool.json").is_file():
        continue
    held = set()
    for branch in ("develop", "staging"):
        held |= set(git(at, "ls-tree", "-z", "--name-only", branch, "--", *[d + "/" for d in DIRS]).split("\0"))
    lacked += [f"{name}: {d}/{f.name}" for d in DIRS for f in sorted((source / d).iterdir()) if f"{d}/{f.name}" not in held]
    said = git(at, "log", "--no-merges", f"--since={start}", "--fixed-strings", "--grep=the tools gained are linked", "--format=", "--name-status", "develop")
    for line in said.splitlines():
        laid += line.startswith("A\t")
        changed += bool(line) and not line.startswith("A\t")
print("\n".join(lacked))
print(f"files of the tools a project lacks: {len(lacked)}")
print(f"links laid since: {laid}")
print(f"files of a project's own changed by it: {changed}")
