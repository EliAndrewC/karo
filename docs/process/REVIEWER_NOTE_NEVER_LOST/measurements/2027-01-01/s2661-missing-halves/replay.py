# Replays develop's commits since a day against the notes' marks as each stood then: which took away a rule or a file a note rested on.
# Usage: replay.py <since, YYYY-MM-DD>, in a tree of the repository. TOLD lines are what make builder-checks would now say.
import json, re, subprocess, sys

def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True).stdout

def states(card, rule):
    return any(re.sub(r"^[\s*-]+", "", l).startswith(f"`{rule}`") for l in card.splitlines())

common = git("rev-parse", "--git-common-dir").strip()
marks = [json.loads(l) for l in open(f"{common}/karo-note-marks/marks.jsonl") if l.strip()]
marks = [m for m in marks if m.get("kind") != "ruling"]
commits = git("log", "--first-parent", "--reverse", "--format=%H %cd", "--date=format-local:%Y-%m-%dT%H:%M:%SZ", f"--since={sys.argv[1]}", "develop").split("\n")
read = told = 0
for line in filter(None, commits):
    sha, at = line.split()
    changed = [l.split("\t") for l in git("diff", "--name-status", "-M", f"{sha}^", sha).splitlines()]
    gone = {f[1] for f in changed if f[0] == "D"}
    cards = {f[1].split("/")[2] for f in changed if re.fullmatch(r"docs/process/[A-Z0-9_]+/CLAUDE\.md", f[1])}
    if not gone and not cards:
        continue
    read += 1
    last = {m["note"]: m for m in marks if m["utc"] <= at}
    for note, m in sorted(last.items()):
        if m["state"] not in ("full", "unmeasured", "partly"):
            continue
        for w in m.get("evidence", []):
            ident, _, rule = w.partition(".")
            if ident in cards and rule:
                old, new = (git("show", f"{c}:docs/process/{ident}/CLAUDE.md") for c in (f"{sha}^", sha))
                lost = states(old, rule) and not states(new, rule)
            else:
                lost = w in gone or ("#" in w and f"docs/process/question-lists/{w.split('#')[0]}" in gone)
            if lost:
                told += 1
                print(f"TOLD {sha[:11]} {note} rests on {f'{rule} of {ident}' if ident in cards and rule else w}")
print(f"{read} commits took a file away or changed a card; TOLD {told}")
