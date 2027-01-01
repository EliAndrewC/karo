# Counts the coverage pieces of 538 landed since a time, and those of them whose commit also edited the coverage page.
import subprocess
import sys


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


CLOSED = "specs/open/features/538-coverage-overhaul/tasks/closed/F538.T"
PAGE = "docs/process/filling-coverage.md"
log = git("log", f"--since={sys.argv[1]}", "--no-merges", "--no-renames", "--name-status", "--format=@%h")
pieces = edited = 0
for commit in log.split("@")[1:]:
    lines = commit.splitlines()
    rows = [line.split("\t") for line in lines[1:] if "\t" in line]
    # a piece is a task whose file sends its builder to the page
    if any(s == "A" and p.startswith(CLOSED) and f"How to run it: {PAGE}" in git("show", f"{lines[0]}:{p}") for s, p in rows):
        pieces += 1
        edited += any(p == PAGE for _, p in rows)
print(f"pieces landed {pieces}")
print(f"pieces that edited the page {edited}")
