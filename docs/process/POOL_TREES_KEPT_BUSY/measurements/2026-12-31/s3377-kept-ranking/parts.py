# splits each filling of a freed builder's place into its four parts, since the time given, the places no task could start at told apart (after the filer's gap.py)
import datetime as D
import json
import os
import re
import statistics
import subprocess
import sys
from pathlib import Path

secs = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
start = secs(sys.argv[1])
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())


def rows(path, word):
    for line in path.open(encoding="utf-8", errors="replace"):
        if word not in line:
            continue
        try:
            d = json.loads(line)
            at = secs(d["utc"])
        except (ValueError, KeyError):
            continue
        if at >= start:
            yield at, d


def launched(d):
    # the prompt is written as the builder's process starts; else the time in its log's name
    try:
        return os.path.getmtime(d["agent_log"] + ".prompt")
    except OSError:
        m = re.search(r"(\d{4}-\d\d-\d\d)T(\d\d)(\d\d)(\d\d)Z\.log", d["agent_log"])
        return secs(f"{m[1]}T{m[2]}:{m[3]}:{m[4]}Z")


# the trees outnumber the builders, so a freed place is filled in any of them: each take goes to the place freed last, since a
# place the builder count or the work leaves open for hours would else be counted into every later one
pool, takes, open_ = [r for r in rows(common / "builder-pool.log", '"tree"') if "light" not in r[1]["tree"]], {}, []
for i, (at, d) in enumerate(pool):
    if d["event"] == "release":
        open_.append(i)
    elif d["event"] == "take" and open_:
        takes[open_.pop()] = (at, d)
lane = [r for r in rows(common / "karo-lane" / "lane.jsonl", '"run-') if r[1].get("move") in ("run-ended", "run-dispatch", "run-places")]
of = lambda move: [r for r in lane if r[1]["move"] == move]
ended, begun, said = of("run-ended"), of("run-dispatch"), of("run-places")
WAITS = "freed since the sweep's last pick"
parts, none, whys = [], 0, {}
for i, (free, d) in enumerate(pool):
    take = takes.get(i)
    end = next((t for t, e in ended if e["task"] == d["detail"] and t >= free - 5), None)
    if take is None or end is None:
        continue
    go = next(((t, e) for t, e in begun if e["task"] == take[1]["detail"] and abs(t - take[0]) < 200), None)
    if go is None:
        continue
    # a pass that looked while the place stood free and began nothing in it says why, unless the place came free after its last pick
    why = next((e["why"] for t, e in said if free <= t < take[0] and e["empty"] and not e["why"].startswith(WAITS)), None)
    if why:
        none += 1
        whys[why[:90]] = whys.get(why[:90], 0) + 1
        continue
    parts.append((end - free, max(0, go[0] - end), max(0, take[0] - max(go[0], end)), launched(go[1]) - take[0], take[0] - free))

p90 = lambda v: sorted(v)[min(len(v) - 1, int(0.9 * len(v)))]
print(f"places no task could start at for a while: {none}")
for why, n in sorted(whys.items(), key=lambda w: -w[1])[:5]:
    print(f"  {n}: {why}")
print(f"places a task could start at: {len(parts)}")
if parts:
    names = ["hand-in to its end read", "end read to the pass that filled the place", "pass to tree taken", "tree taken to process", "place free to tree taken"]
    for name, v in zip(names, zip(*parts)):
        print(f"{name}: median {statistics.median(v):.0f} s, 90th percentile {p90(v):.0f} s")
