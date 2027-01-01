# Counts the hand-ins stopped on a conflict in documents alone whose builder then compiled with no edit of code, and what make builder-checks spared.
import glob, json, os, re, sys
from datetime import datetime

start = sys.argv[1][:19] + "Z"
git = "/karo/.git/"


def rows(path, words):
    with open(path, errors="replace") as lines:
        for line in lines:
            if any(w in line for w in words):
                try:
                    yield json.loads(line)
                except ValueError:
                    continue


def document(path):
    path = path.split(" (")[0]
    return path.startswith("specs/") or path.endswith(".md") or (path.startswith("docs/") and ".settings/" not in path) or ".tooling/logs/" in path


pool = list(rows(git + "builder-pool.log", ['"hand-in-conflict"', '"done"', '"release"']))
stops = []
for i, e in enumerate(pool):
    if e["event"] == "hand-in-conflict" and e["utc"] >= start and e.get("paths") and all(map(document, e["paths"])):
        ends = (f["utc"] for f in pool[i + 1:] if f.get("tree") == e["tree"] and f["event"] in ("done", "release"))
        stops.append({"from": e["utc"], "to": next(ends, "9"), "tree": e["tree"], "task": e["detail"], "built": [], "one": 0})

spared = []
for path in glob.glob(git + "karo-events/*.jsonl"):
    if os.path.getmtime(path) < datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp():
        continue
    for e in rows(path, ['"step":"build"', '"step":"meets-staging"']):
        at, make = e.get("t0", "")[:19] + "Z", e.get("make")
        if at < start:
            continue
        if e["step"] == "meets-staging":
            if e.get("code") == 4:
                spared.append((e.get("clone"), at))
            continue
        for s in stops:
            if s["tree"] == e.get("clone") and s["from"] <= at <= s["to"]:
                if make == "builder-checks":
                    s["built"].append(at)
                s["one"] += make == "rust-test"

# an edit of code: by Edit or Write, or a shell command that writes a file and names one of code
WRITES = re.compile(r"(sed -i|perl -\S*i|cat >|tee |python3? |git (show|checkout|restore))[^\n]*")
CODE = re.compile(r"\.(rs|sh|mk|toml)\b")


# the parts of the messages in `tree`'s transcripts from `since` to `to`
def parts(tree, since, to, kind):
    name = re.search(r"worktrees/(.+)", tree).group(1)
    for path in glob.glob(os.path.expanduser(f"~/.claude/projects/*--worktrees-{name}/**/*.jsonl"), recursive=True):
        if os.path.getmtime(path) < datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp():
            continue
        for e in rows(path, [f'"{kind}"']):
            if since <= e.get("timestamp", "")[:19] + "Z" <= to:
                for x in (e.get("message") or {}).get("content") or []:
                    if isinstance(x, dict) and x.get("type") == kind:
                        yield x


def edited(tree, since, to):
    for x in parts(tree, since, to, "tool_use"):
        given = x["input"]
        if x["name"] in ("Edit", "Write") and CODE.search(given.get("file_path", "")):
            return True
        if x["name"] == "Bash" and WRITES.search(given.get("command", "")) and CODE.search(given["command"]):
            return True
    return False


# whether a hand-in asked for a crate's green after a run that had compiled nothing, with no edit of code between
def asked_all_the_same(tree, at):
    to = next((e["utc"] for e in pool if e["utc"] > at and e.get("tree") == tree and e["event"] in ("done", "release")), "9")
    said = any("no green make builder-checks stands for rust/" in json.dumps(x.get("content")) for x in parts(tree, at, to, "tool_result"))
    return said and not edited(tree, at, to)


again = [s for s in stops if s["built"] and not edited(s["tree"], s["from"], s["built"][0])]
for s in again:
    print(f"  {s['from']} {s['task']} {os.path.basename(s['tree'])}: {len(s['built'])} build(s)")
print(f"stops on documents alone {len(stops)}")
print(f"compiled after with no edit of code {len(again)}")
print(f"stops with a make rust-test after {sum(1 for s in stops if s['one'])}")
print(f"runs of make builder-checks that compiled nothing after a stop {len(spared)}")
print(f"asked for a green after one of them {sum(1 for s in spared if asked_all_the_same(*s))}")
