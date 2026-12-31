# Counts the run-list builders' ends that the runner read, or briefed again on, later than the status line's 300 s of quiet, and the
# builders that started later than that after their brief. Its one word is the first time counted.
import collections, datetime, json, subprocess, sys

GRACE = 300
start = sys.argv[1]
common = subprocess.run(
    ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True
).stdout.strip()


def at(s):
    return datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def rows(path, marks):
    out = []
    for line in open(path):
        if any(f'"{m}"' in line for m in marks):
            try:
                out.append(json.loads(line))
            except ValueError:
                pass
    return [r for r in out if r.get("utc", "") >= start]


def told(name, waits):
    waits.sort()
    n = len(waits)
    if n:
        print(f"{name}: n {n}, median {waits[n // 2]:.0f} s, p99 {waits[int(0.99 * n)]:.0f} s, longest {waits[-1]:.0f} s")
    return 100 * sum(w > GRACE for w in waits) / n if n else 0.0


lane = rows(f"{common}/karo-lane/lane.jsonl", ["run-dispatch", "run-ended"])
pool = [r for r in rows(f"{common}/builder-pool.log", ["brief", "builder-ended"]) if r["event"] in ("brief", "builder-ended")]
read = {r["agent_log"]: at(r["utc"]) for r in lane if r.get("move") == "run-ended"}
ends = []
for d in (r for r in lane if r.get("move") == "run-dispatch"):
    done = read.get(d.get("agent_log"))
    # the runner's lines carry the start of their sweep, up to some seconds before a stop they were written after
    mine = [
        at(p["utc"])
        for p in pool
        if done and p["event"] == "builder-ended" and p["tree"] == d.get("builder") and p.get("detail") == d["task"]
        and at(d["utc"]) <= at(p["utc"]) <= done + 60
    ]
    if mine:
        ends.append(max(0, done - max(mine)))
trees = collections.defaultdict(list)
for p in pool:
    trees[p["tree"]].append(p)
starts = [
    at(b["started"]) - at(a["utc"])
    for lines in trees.values()
    for a, b in zip(lines, lines[1:])
    if a["event"] == "brief" and b["event"] == "builder-ended" and b.get("started") and not (a.get("hand") or a.get("runner"))
]
late, slow = told("end to the runner's reading", ends), told("brief to the builder's start", starts)
print(f"ends read past the quiet, percent: {late:.1f}")
print(f"starts past the quiet, percent: {slow:.1f}")
print(f"ends counted: {len(ends)}")
