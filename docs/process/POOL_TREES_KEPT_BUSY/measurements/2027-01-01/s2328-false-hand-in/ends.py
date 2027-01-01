# counts the runner's builder ends since a time that were logged wrongly: as handed in with no hand-in of the task, or as owing when done
import json, re, subprocess, sys

since = sys.argv[1] if len(sys.argv) > 1 else ""
common = subprocess.check_output(["git", "rev-parse", "--git-common-dir"], text=True).strip()


def rows(path):
    for line in open(path, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            continue


def names(text):
    feature, _, ids = text.partition(" ")
    return {(feature, i) for i in ids.split(",") if i}


closed = {}  # task -> when it was first handed in or withdrawn
pool = list(rows(common + "/builder-pool.log"))
for r in pool:
    if r.get("event") in ("done", "withdrawn"):
        for n in names(r.get("detail", "")):
            closed.setdefault(n, r.get("utc", ""))
read = false_done = woken_done = 0
lane = list(rows(common + "/karo-lane/lane.jsonl"))
for r in lane:
    if r.get("event") != "owed" or r.get("why") != "run" or r.get("utc", "") < since:
        continue
    line, own = r.get("line", ""), names(r.get("task", ""))
    read += 1
    done = any(n in closed and closed[n] <= r["utc"] for n in own)
    sent = [m for m in lane if m.get("move") == "run-dispatch" and m.get("task") == r.get("task") and m["utc"] <= r["utc"]]
    # the bug's shape: no hand-in of its own, and another task's `done` in its tree since its dispatch line
    other = sent and any(
        p.get("event") in ("done", "withdrawn")
        and p.get("tree") == sent[-1].get("builder")
        and sent[-1]["utc"] <= p.get("utc", "") <= r["utc"]
        and not names(p.get("detail", "")) & own
        for p in pool
    )
    if "handed in, nothing owed" in line and not done and other:
        false_done += 1
        print("false:", r["utc"], r.get("task"))
    if re.search(r" ended - STATE: .*STOP POINT met.*FOR THE SESSION: nothing owed \(its report", line) and done:
        woken_done += 1
print("ends read", read)
print("read as handed in with no hand-in", false_done)
print("done and woke for nothing", woken_done)
