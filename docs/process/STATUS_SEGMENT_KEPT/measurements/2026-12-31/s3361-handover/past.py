# Counts the past handovers, a run-list builder's stop followed in the same hold by a new brief, that the 300 s of quiet covers whole, and
# the run-list builders that ended in a tree still held with no stop recorded, which the quiet never leaves out. Its one word is the first time counted.
import json, subprocess, sys

from datetime import datetime

common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True
).stdout.strip()


def at(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


last, waits, stops = {}, [], []
for line in open(f"{common}/builder-pool.log"):
    try:
        r = json.loads(line)
    except ValueError:
        continue
    if not isinstance(r, dict) or r.get("utc", "") < sys.argv[1]:
        continue
    tree, event = r.get("tree"), r.get("event")
    if event == "brief" and not (r.get("hand") or r.get("runner")) and last.get(tree, {}).get("detail") == r.get("detail"):
        waits.append((at(r["utc"]) - at(last[tree]["utc"]), r["detail"], r["utc"]))
    if event in ("builder-ended", "done", "release"):
        stops.append((tree, r.get("detail"), at(r["utc"])))
    if event == "builder-ended":
        last[tree] = r
    elif event in ("brief", "take", "release", "done"):
        last.pop(tree, None)
waits.sort()
print(f"handovers: {len(waits)}, covered whole: {sum(w[0] < 300 for w in waits)}")
for wait, task, utc in waits[-5:]:
    print(f"  {wait:.0f} s  {task}  briefed {utc}")
sent, dead, ends = {}, 0, 0
for line in open(f"{common}/karo-lane/lane.jsonl"):
    if '"run-dispatch"' not in line and '"run-ended"' not in line:
        continue
    r = json.loads(line)
    if r["utc"] < sys.argv[1]:
        continue
    if r.get("move") == "run-dispatch":
        sent[r["agent_log"]] = r
    elif r.get("move") == "run-ended" and r["agent_log"] in sent:
        d = sent[r["agent_log"]]
        ends += 1
        mine = [s for s in stops if s[0] == d.get("builder") and s[1] == d["task"] and at(d["utc"]) <= s[2] <= at(r["utc"]) + 60]
        dead += not mine
print(f"ends: {ends}, in a held tree with no stop recorded: {dead}")
