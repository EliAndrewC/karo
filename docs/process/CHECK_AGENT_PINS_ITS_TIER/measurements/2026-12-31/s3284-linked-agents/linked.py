# The three figures of S3284's looks: python3 linked.py. Over `develop` of each project of the tools' store that links agents from a kept build:
# the linked agents with a row of its own table (a copy), its own agents with none, and how many it links. Reads git, writes nothing.
import glob
import json
import os
import subprocess

STORE = os.environ.get("KARO_TOOLS_DIR") or os.path.expanduser("~/.cache/l7r-tools")
AGENTS = ".claude/agents/"


def git(clone, *args):
    return subprocess.run(["git", "-C", clone, *args], capture_output=True, text=True)


copies, bare, links = 0, 0, 0
for clone in sorted({open(f).read().strip() for f in glob.glob(f"{STORE}/projects/*/clone")}):
    table = git(clone, "show", "develop:.settings/agent-models.json")
    if table.returncode:
        continue
    rows = json.loads(table.stdout)
    linked, own = set(), set()
    for line in git(clone, "ls-tree", "develop", AGENTS).stdout.splitlines():
        (mode, _, blob), path = line.split("\t")[0].split(), line.split("\t")[1]
        name = os.path.basename(path).removesuffix(".md")
        away = mode == "120000" and git(clone, "cat-file", "blob", blob).stdout.startswith(STORE + "/")
        (linked if away else own).add(name)
    if linked:
        copies, bare, links = copies + len(linked & rows.keys()), bare + len(own - rows.keys()), links + len(linked)
print(f"rows copied from the tools {copies}")
print(f"own agents with no row {bare}")
print(f"agents linked from the tools {links}")
