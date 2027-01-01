# PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at
# finds, for each standing hook, the minutes its timed runs took and how often it refused, and how often its way round was used
# usage: hooks.py <from, ISO UTC> [<to>]; the time rows leave out runs of a call whose hooks took under a second together
import collections, glob, json, os, sys, tarfile

lo = sys.argv[1]
hi = sys.argv[2] if len(sys.argv) > 2 else "9"
home = os.path.expanduser("~/.claude/guard-log/")
mins, runs = collections.Counter(), collections.Counter()
for name in ("stop-timing.1.tsv", "stop-timing.tsv"):
    if not os.path.exists(home + name):
        continue
    for line in open(home + name, errors="replace"):
        p = line.rstrip("\n").split("\t")
        if len(p) < 4 or not lo <= p[0] < hi or "/" in p[2] or p[2] == "(all)":
            continue
        try:
            mins[p[2].removesuffix("-hooks")] += float(p[3]) / 60
        except ValueError:
            continue
        runs[p[2].removesuffix("-hooks")] += 1


def entries():
    for day in sorted(glob.glob(home + "archive/*.tar.gz")):
        if lo[:10] <= os.path.basename(day)[:10] <= hi[:10]:
            with tarfile.open(day) as t:
                for m in t:
                    if m.isfile() and m.name.endswith(".json"):
                        yield t.extractfile(m).read()
    for f in glob.glob(home + "20*.json"):
        with open(f, "rb") as h:
            yield h.read()


fired = collections.defaultdict(collections.Counter)
for raw in entries():
    try:
        j = json.loads(raw)
    except ValueError:
        continue
    if isinstance(j, dict) and lo <= j.get("utc", "") < hi and j.get("session_name") != "unknown":
        fired[j["guard"]][j["event"]] += 1
print("hook | minutes | timed runs | refused | way round | changed | told")
for g in sorted(set(fired) | set(mins), key=lambda g: -mins[g]):
    f = fired[g]
    print(f"{g} | {mins[g]:.1f} | {runs[g]} | {f['blocked'] + f['refused']} | {f['escaped']} | {f['rewrote']} | {f['reminded']}")
