# Each past commit that added a file of a kind no rule merges by its name, put to `karo-gate check merge-rules` as its builder would have
# been: the reasons its own `keyed/tests/tree.rs` held, its own .gitattributes and the files it added. Prints each commit refused and the counts.
# Run: python3 -I past.py <the repository> <a built karo-gate-checks> <an empty scratch directory> <since>
import json
import os
import re
import subprocess
import sys

repo, gate, scratch, since = sys.argv[1:5]
TREE = "rust/gate/crates/land_carry/src/carry/keyed/tests/tree.rs"
REASONS = "rust/gate/crates/core/merge-reasons.json"
KINDS = [":(exclude)*.rs", ":(exclude)*.md", ":(exclude)*.sh", ":(exclude)*.jsonl", ":(exclude,glob)scripts/make/*.mk"]


def git(where, *args):
    return subprocess.run(["git", "-C", where, *args], capture_output=True, text=True).stdout


def reasons(source):
    if "const NO_RULE_NEEDED" not in source or "const BY_HAND" not in source:
        return None
    places = source.split("const NO_RULE_NEEDED", 1)[1].split("\n];", 1)[0]
    by_hand = source.split("const BY_HAND", 1)[1].split("\n];", 1)[0]
    found = re.findall(r'\(\s*"([^"]+)",\s*"[^"]+",?\s*\)', places)
    found += re.findall(r'^\s*"([^"]+)",$', by_hand, re.M)
    return {"stood": found + ["docs/generated/make-targets.html"]}


asked = refused = unread = 0
for commit in git(repo, "log", "--no-merges", "--format=%h", f"--since={since}", "develop").split():
    names = git(repo, "diff-tree", "-r", "--no-renames", "--diff-filter=A", "--name-only", "--no-commit-id", commit, "--", *KINDS).splitlines()
    if not names:
        continue
    listed = reasons(git(repo, "show", f"{commit}:{TREE}"))
    if listed is None:
        unread += 1
        continue
    root = os.path.join(scratch, commit)
    os.makedirs(root)
    git(root, "init", "-q")
    git(root, "-c", "user.name=x", "-c", "user.email=x@x", "commit", "-q", "--allow-empty", "-m", "before")
    links = set(re.findall(r"^:\S+ 120000 .*\t(.*)$", git(repo, "diff-tree", "-r", "--no-renames", commit), re.M))
    files = {n: "a\n" for n in names if n not in links}
    files[".gitattributes"] = git(repo, "show", f"{commit}:.gitattributes")
    files[REASONS] = json.dumps({**listed, "the check's own": [REASONS, ".gitattributes"]})
    for path, text in files.items():
        at = os.path.join(root, path)
        os.makedirs(os.path.dirname(at), exist_ok=True)
        with open(at, "w") as out:
            out.write(text)
    env = {k: v for k, v in os.environ.items() if k not in ("KARO_DELTA_BASE", "KARO_TREE_READ")}
    got = subprocess.run([gate, "check", "merge-rules", "--delta", root], capture_output=True, text=True, cwd=root, env=env)
    asked += 1
    if got.returncode:
        refused += 1
        print(commit, git(repo, "show", "-s", "--format=%cI %s", commit).strip()[:110])
        print("   ", "; ".join(re.findall(r"^check-merge-rules: (.*?): a new", got.stderr, re.M)) or got.stderr[:200])
print(f"asked {asked}, refused {refused}, no list to read {unread}")
