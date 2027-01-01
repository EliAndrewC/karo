"""Counts the checks of promotion and the sessions' make calls that say their processor seconds (S3658).

Usage: python3 -I told.py <from, UTC> [calls]
WITHOUT: of the checks named by the lane's `run` lines of the check tier from then on, the per cent that say no `cpu`. IMPOSSIBLE: those that say more seconds
than all cores have in their time, which is told to the hundredth of a minute. STEPS TOLD: the steps `promotion:*` and `make:*` of which `make
step-times` kept processor seconds on a day that began after then.
With `calls`, how much of each session's call its command's own `run` line fills, the followed commands left out, whose runs are told by their own lines.
"""
import collections, datetime, glob, json, os, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
since = ts(sys.argv[1])
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip()


def lines(path, word):
    for l in open(path, errors="replace"):
        if word in l:
            try:
                yield json.loads(l)
            except ValueError:
                continue


checks = []
for v in lines(root + "/karo-lane/lane.jsonl", '"event":"run"'):
    if v.get("tier") == "check" and ts(v["utc"]) >= since:
        checks += [c for c in v.get("checks", []) if "minutes" in c]
none = sum("cpu" not in c for c in checks)
over = sum(c.get("cpu", 0) > (c["minutes"] * 60 + 0.4) * os.cpu_count() for c in checks)
told = set()
for v in lines(root + "/karo-lane/step-times.jsonl", '"cpu"'):
    if v["step"].startswith(("promotion:", "make:")) and v.get("cpu") is not None and ts(v["day"] + "T00:00:00Z") >= since:
        told.add(v["step"])
print(f"{len(checks)} checks; WITHOUT {100 * none // max(len(checks), 1)}, IMPOSSIBLE {over}, STEPS TOLD {len(told)}")

if "calls" in sys.argv:
    wholes, calls = collections.defaultdict(list), []
    for path in glob.glob(root + "/karo-events/*.jsonl"):
        for v in lines(path, '"make"'):
            if v.get("ev") == "Phase" and v.get("step") == "run" and v.get("t0") and v.get("t1") and ts(v["t1"]) >= since:
                wholes[v.get("make"), v.get("sid")].append((ts(v["t0"]), ts(v["t1"])))
            elif v.get("ev") == "PostToolUse" and v.get("make") and not v.get("bg") and len(v.get("makes") or []) < 2 and v.get("ms"):
                to = ts(v["t"])
                if to >= since and v["make"] not in ("builder-checks", "rust-test"):
                    calls.append((v["make"], v.get("sid"), to - v["ms"] / 1000, to))
    shares = []
    for make, sid, a, b in calls:
        own = [y - x for x, y in wholes[make, sid] if x >= a - 1 and y <= b + 1]
        shares.append(max(own, default=0) / (b - a))
    for line in (0.5, 0.8, 0.9):
        print(f"filled {line} or more: {sum(s >= line for s in shares)} of {len(shares)} calls")
