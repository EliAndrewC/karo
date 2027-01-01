# Finds how long builds waited for a first compiler place since <UTC time>, how many of the long waits stood beside another tree's wide build,
# how long promotion's builds took for their work, and how many places grown builds gave back
import glob
import json
import os
import sys
from datetime import datetime

since = sys.argv[1]
until = sys.argv[2] if len(sys.argv) > 2 else "9"


def at(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def rows(files, *words):
    for f in files:
        with open(f, errors="ignore") as lines:
            for line in lines:
                if all(w in line for w in words):
                    try:
                        row = json.loads(line)
                    except ValueError:
                        continue
                    if isinstance(row, dict) and since <= row.get("t0", "") < until:
                        yield row


# promotion's lines and the builders' stand in the features' logs alike; one line filed twice is one
seen = {}
for r in rows(glob.glob("/karo/.git/karo-events/*.jsonl"), '"Phase"', '"t1"'):
    seen[(r["t0"], r["t1"], r.get("clone"), r.get("step"), r.get("run"))] = r
waits, builds = [], []
for r in seen.values():
    a, b = at(r["t0"]), at(r["t1"])
    if r.get("step") == "slot-wait":
        waits.append((b - a, a, b, r))
    elif (r.get("cpu") or 0) > 60 and r.get("step") != "test":
        builds.append((a, b, r))
long = [w for w in waits if w[0] >= 60]
beside = 0
for _, a, b, r in long:
    share = [min(b, d) - max(a, c) for c, d, q in builds if q.get("clone") != r.get("clone")]
    beside += sum(s for s in share if s > 0) >= (b - a) / 2
print("waits:", len(waits), "of", round(sum(w[0] for w in waits)), "seconds")
print("waits of 60 s or more:", len(long), "of them beside another tree's build of over 60 CPU seconds:", beside)
print("waits over 300 s:", sum(w[0] > 300 for w in waits))
mine = [(b - a) / r["cpu"] for a, b, r in builds if r["clone"].endswith("/check") and r["step"] == "build"]
mine.sort()
print("promotion's builds:", len(mine), "median seconds for each CPU second:", round(mine[len(mine) // 2], 2) if mine else 0)
held = [os.path.expanduser("~/.cache/karo-build-slots/holds%s.jsonl" % n) for n in ("", ".1")]
held = [f for f in held if os.path.exists(f)]
print("places given back:", sum(r.get("gave", 0) for r in rows(held, '"Lack"')))
