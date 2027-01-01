#!/usr/bin/env python3
# How many changes that make changes-short calls taken out had their removal withdrawn, and how many whose removal landed it calls something else.
# look.py [file]: run in the repository; <file> is a kept text of make changes-short, read in place of a new one
# PROCESS: PROCESS_REVIEWED_DAILY.short_changes_asked
import re, subprocess, sys

run = lambda *w: subprocess.run(w, capture_output=True, text=True).stdout
text = open(sys.argv[1]).read() if len(sys.argv) > 1 else run("make", "-s", "changes-short")
heads, landed = {}, set()
for line in run("git", "grep", "-E", "^(watch|withdrawn): ", "staging", "--", "specs").splitlines():
    path, head, said = re.match(r"staging:([^:]+):(\w+): (.*)", line).groups()
    heads.setdefault(path.rsplit("/", 1)[1][:-3], {})[head] = said
for path in run("git", "ls-tree", "-r", "--name-only", "develop", "--", "specs").splitlines():
    if "/closed/" in path:
        landed.add(path.rsplit("/", 1)[1][:-3])
false = hidden = read = removals = 0
for task, rest in re.findall(r"^- \*\*L\d+\. (.+?)\*\* (.*)", text, re.M):
    read += 1
    own = [(t, h) for t, h in heads.items() if h.get("watch") == f"the daily review, {task} taken out"]
    removals += bool(own)
    done = any("withdrawn" not in h and t in landed for t, h in own)
    gone = any(re.search("rule is gone|and the rule with it", h.get("withdrawn", "")) for _, h in own)
    out = "; TAKEN OUT (" in rest
    false += bool(own) and out and not done and not gone
    hidden += done and not out
print("called taken out, the removal withdrawn:", false)
print("removal landed, called something else:", hidden)
print("changes with a removal task:", removals)
print("changes read:", read)
