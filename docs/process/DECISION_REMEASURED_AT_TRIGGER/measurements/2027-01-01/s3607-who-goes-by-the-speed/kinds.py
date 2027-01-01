"""Finds which logged steps take longer when the processor is slow, by the share of their time that they compute (S3607).

Usage: python3 -I kinds.py [<from, UTC> [<until, UTC>]]; the results were read from 2026-12-28T08:00:00Z until 2027-01-01T14:30:00Z.
Green `Phase` lines of every event log, each beside the sampler's lines of its own span (6 s wider at each end). A run's time is put right by the
wait for a processor alone, secs / (1 + stall / 12), and only runs up to a stall of 15 (1.24 in 2.24) count. SHARE: a step's processor seconds over
its seconds put right so, of its runs that log them. TIMES: the median at a mean cap of 20 W or less over that at 24 W or more, of steps
with 20 runs or more at each and a median of 0.05 s or more. SLOPE: how the time goes by the speed, the power p of 1 / speed^p, by least
squares on logarithms within the step.
With no <until>, a look's: of the steps with runs enough from <from> on that compute, by the line of 0.5, the per cent whose SLOPE is under 0.2, so
that the speed is taken out of them wrongly; and of the lines `make step-times` kept of the days since, how many steps it told as computing, and
the per cent of the steps it told a kind of that were of two kinds on two days.
"""
import bisect, collections, datetime, glob, json, math, statistics as st, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/karo-events"
fresh = ts(sys.argv[1] if len(sys.argv) > 1 else "2026-12-28T08:00:00Z")
until = ts(sys.argv[2]) if len(sys.argv) > 2 else math.inf
S = []
for path in glob.glob(root + "/samples/mem-samples*.jsonl"):
    for l in open(path, errors="replace"):
        if '"cpu_ghz"' in l and '"cpu_limit_w"' in l:
            try:
                v = json.loads(l)
            except ValueError:
                continue
            if v.get("cpu_ghz") and v.get("cpu_limit_w") and fresh <= ts(v["utc"]) < until:
                S.append((ts(v["utc"]), v["own"]["cpu_some"][1], v["cpu_ghz"], v["cpu_limit_w"]))
S.sort()
at, sums = [s[0] for s in S], [(0.0, 0.0, 0.0)]
for s in S:
    sums.append(tuple(a + b for a, b in zip(sums[-1], s[1:])))


def load(a, b):
    i, j = bisect.bisect_left(at, a - 6), bisect.bisect_right(at, b + 6)
    return [(y - x) / (j - i) for x, y in zip(sums[i], sums[j])] if j > i else None


R = collections.defaultdict(list)
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l:
            continue
        try:
            v = json.loads(l)
            a, b = ts(v["t0"]), ts(v["t1"])
        except (ValueError, KeyError, AttributeError):
            continue
        q = load(a, b) if v.get("ev") == "Phase" and not v.get("code") and fresh <= a < b < until else None
        if q and q[0] <= 15:
            R[(v.get("make") or v.get("src", "")) + ":" + v.get("step", "")].append(((b - a) / (1 + q[0] / 12), q[1], q[2], v.get("cpu")))

# the steps that are git's work: a cherry-pick, a checkout, staging, a commit, a push, a fetch, a branch moved
GIT = ("apply:pick", "apply:detach", "tick:stage", ":commit", ":swap", ":meets-staging", ":green-tree", "push", "fetch", "merge", "rebase", "git")
rows = []
for step, rs in R.items():
    low, high = [r[0] for r in rs if r[2] <= 20], [r[0] for r in rs if r[2] >= 24]
    git = any(g in step for g in GIT)
    if min(len(low), len(high)) < (5 if git else 20) or st.median(r[0] for r in rs) < .05:
        continue
    had = [r for r in rs if r[3] is not None]
    share = sum(r[3] for r in had) / sum(r[0] for r in had) if len(had) >= 20 else None
    x, y = [math.log(r[1]) for r in rs], [math.log(r[0]) for r in rs]
    mx, my = st.mean(x), st.mean(y)
    slope = -sum((a - mx) * (b - my) for a, b in zip(x, y)) / sum((a - mx) ** 2 for a in x)
    rows.append((step, len(low), len(high), share, st.median(low) / st.median(high), slope))
gits = [r for r in rows if any(g in r[0] for g in GIT)]
rows = [r for r in rows if min(r[1:3]) >= 20]
if len(sys.argv) < 3:
    kinds = collections.defaultdict(set)
    for l in open(root.replace("karo-events", "karo-lane") + "/step-times.jsonl"):
        v = json.loads(l)
        if ts(v["day"] + "T23:59:59Z") > fresh and v.get("kind", "unknown") != "unknown":
            kinds[v["step"]].add(v["kind"])
    told, two = sum("computes" in k for k in kinds.values()), sum(len(k) > 1 for k in kinds.values())
    of = [r for r in rows if r[3] is not None and r[3] >= .5]
    if len(of) < 10:
        sys.exit(f"{len(of)} steps that compute with runs enough at both caps, too few to tell")
    print(f"{len(of)} steps that compute: NOT BY THE SPEED {100 * sum(r[5] < .2 for r in of) / len(of):.0f} percent; "
          f"TOLD COMPUTING {told}; OF TWO KINDS {100 * two / max(len(kinds), 1):.0f} percent")
    sys.exit()
ghz = [st.median(s[2] for s in S if (s[3] <= 20) == side and (side or s[3] >= 24)) for side in (True, False)]
print(f"{len(S)} samples; speed {ghz[0]:.2f} GHz at 20 W or less, {ghz[1]:.2f} at 24 or more; {len(rows)} steps of {len(R)} with runs enough at both")
print("share of the time computed: steps, runs, TIMES (quartiles), SLOPE (median)")
for name, a, b in (("none logged", None, None), ("under 0.1", -1, .1), ("0.1 to 0.3", .1, .3), ("0.3 to 0.5", .3, .5), ("0.5 to 0.7", .5, .7), ("0.7 to 1", .7, 1), ("1 and over", 1, 1e9)):
    of = [r for r in rows if (r[3] is None if a is None else r[3] is not None and a <= r[3] < b)]
    if of:
        q = st.quantiles([r[4] for r in of], n=4) if len(of) > 1 else [of[0][4]] * 3
        print(f"{name:12} {len(of):4} {sum(r[1] + r[2] for r in of):7}  {q[1]:.2f} ({q[0]:.2f} to {q[2]:.2f})  {st.median(r[5] for r in of):.2f}")
for want in (lambda r: r[3] is None, lambda r: r[3] is not None and r[3] < .5, lambda r: r[3] is not None and r[3] >= .5):
    print("\nstep, runs low and high, share, TIMES, SLOPE")
    for r in sorted((r for r in rows if want(r)), key=lambda r: -r[1] - r[2])[:80]:
        print(f"{r[0][:44]:44} {r[1]:5} {r[2]:5} {'-' if r[3] is None else format(r[3], '.2f'):>5} {r[4]:.2f} {r[5]:.2f}")
print("\ngit's own steps, 5 runs or more at each: step, runs low and high, share, TIMES, SLOPE")
for r in gits:
    print(f"{r[0][:44]:44} {r[1]:5} {r[2]:5} {'-' if r[3] is None else format(r[3], '.2f'):>5} {r[4]:.2f} {r[5]:.2f}")
