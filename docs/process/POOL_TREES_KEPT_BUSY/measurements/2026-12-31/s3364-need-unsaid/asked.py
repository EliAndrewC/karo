# Counts the filings that make task-add asked "does it wait for that task?" since a time, and how each was answered; and the builders that
# stopped for a task which their own task's first text said it is built on, with no wait written.
# Usage: asked.py <since, YYYY-MM-DDTHH:MM:SSZ>, from any tree of the clone. Reads the guard log, the lane's log and git; writes nothing.
import json, re, subprocess, sys

since = sys.argv[1]


def run(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout


common = run("git", "rev-parse", "--path-format=absolute", "--git-common-dir").strip()
log = run("make", "-s", "guard-log", "GUARD=task-add", "SINCE=" + since[:10])
asked = set()
for line in log.splitlines():
    if line[:19] >= since[:19] and "refused/needs:asked" in line:
        asked.add(line.split("refused/needs:asked", 1)[1].strip().lstrip("- ").strip()[:60])

# each task file added since, as it was first committed
out = run("git", "log", "staging", "--since=" + since, "--diff-filter=A", "--no-renames", "--format=@%h", "--name-only", "--", "specs/open")
first, commit = {}, ""
for line in out.splitlines():
    if line.startswith("@"):
        commit = line[1:]
    m = re.search(r"/(S\d+|F\d+\.T\d+[a-z]?)\.md$", line)
    if m:
        first[m[1]] = f"{commit}:{line}"  # the oldest is read last
whole = subprocess.run(["git", "cat-file", "--batch"], input="\n".join(first.values()).encode(), capture_output=True).stdout
filed, at = {}, 0
for task in first:
    end = whole.index(b"\n", at)
    size = int(whole[at:end].split()[2])
    filed[task] = whole[end + 1 : end + 1 + size].decode(errors="replace")
    at = end + size + 2

waits = no = 0
for text in filed.values():
    title = re.search(r"^title: (.*)$", text, re.M)
    if title and any(a and title[1].startswith(a) for a in asked):
        if re.search(r"^waits-on: ", text, re.M):
            waits += 1
        else:
            no += 1

stopped = 0
NEED = r"(?i)\b(?:built (?:on|upon|from|after)|builds (?:on|upon)|once|after|needs?|waits? for|the way)\b[^.\n]{0,60}"
for line in open(common + "/karo-lane/lane.jsonl", errors="replace"):
    if '"run-early"' not in line:
        continue
    move = json.loads(line)
    if move.get("move") != "run-early" or move["utc"] < since or not move.get("after"):
        continue
    task = move["task"].replace("standalone ", "")
    m = re.fullmatch(r"(\d+) (T\d+[a-z]?)", task)
    text = filed.get(f"F{m[1]}.{m[2]}" if m else task, "")
    if not text or re.search(r"^waits-on: ", text, re.M):
        continue
    body = text.split("\n### ")[0]
    on = re.findall(r"[ST]\d+", move["after"])
    if any(re.search(NEED + i + r"\b", body) for i in on) or re.search(r"(?m)^(?:Built|Builds) (?:on|upon|from|after) ", body):
        stopped += 1
        print(f"stopped: {task} for {move['after']}")

print(f"builders stopped for a task theirs said it is built on: {stopped}")
print(f"asked and filed: {waits + no}, with a wait {waits}, with none {no}")
print(f"share of those asked that waited for nothing, in %: {100 * no // max(waits + no, 1)}")
print(f"filings asked: {len(asked)}")
