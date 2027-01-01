# prints, since the time given, how many projects were made ready by make project-add, how many of their first tasks no builder began, and how many builders found no agent file
import json
import subprocess
import sys
import tomllib
from pathlib import Path

start = sys.argv[1]
top = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip())
projects = tomllib.loads((top / ".settings/project/projects.toml").read_text(encoding="utf-8"))["projects"]


def rows(path):
    if not path.is_file():
        return
    for line in path.open(encoding="utf-8", errors="replace"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("utc", "") >= start:
            yield d


ready = waiting = agentless = 0
for row in projects.values():
    common = Path(row["path"]) / ".git"
    made = any(d.get("event") == "make" and d.get("detail") == "coordinator" for d in rows(common / "builder-pool.log"))
    began = 0
    for d in rows(common / "karo-lane" / "lane.jsonl"):
        if d.get("move") != "run-dispatch":
            continue
        err = Path(d["agent_log"] + ".err")
        said = err.read_text(encoding="utf-8", errors="replace") if err.is_file() else ""
        if "--agent '" in said and "' not found" in said:
            agentless += 1
        else:
            began += 1
    if made:
        ready += 1
        listed = subprocess.run(["git", "-C", row["path"], "ls-tree", "-r", "--name-only", "develop", "specs/"], capture_output=True, text=True).stdout
        waiting += "/S" in listed and began == 0
print(f"projects made ready: {ready}")
print(f"projects made ready with a task filed and none begun: {waiting}")
print(f"builders started with no agent file: {agentless}")
print(f"builders lost to a step left out of a project's setup: {waiting + agentless}")
