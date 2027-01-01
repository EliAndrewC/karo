"""Whether the processor's speed belongs in the factor a time is judged with: S2330's test, set on 2026-12-28, over four days of samples (S3520).

Usage: python3 -I speed_days.py [<from, UTC> [<until, UTC>]]; the results were read from 2026-12-28T08:00:00Z until 2027-01-01T07:30:00Z.
With no <until>, a look's: its two figures alone, of the hours from <from> on.
The steps, runs and load of ../../2026-12-28/speed-beside-load/speed.py, whose ranking is too slow for days of samples. A form is
(1 + stall / 12) / speed^p. THE TEST: p = 0.5 is kept only where the whole 95 in 100 range of its scatter over the stall's alone is under 1, and
where whole hours held against the hour before come nearer with it. Other powers are printed beside it. The range draws whole hours again, since
runs of one hour share a load. Then past_cases.py's count at each power: false misses excused, and planted slowdowns of 2 and 3 excused.
"""
import bisect, collections, datetime, glob, json, math, random, statistics as st, subprocess, sys

STEPS = ("check:md-size", "check:spec-lint", "check:comment-form", "check:process-idents")
POWERS, LINE, TRUSTED = (0, .25, .5, .75, 1, 1.25), 1.5, 2.24
ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/karo-events"
fresh = ts(sys.argv[1] if len(sys.argv) > 1 else "2026-12-28T08:00:00Z")
until = ts(sys.argv[2]) if len(sys.argv) > 2 else math.inf

S = []
for path in glob.glob(root + "/samples/mem-samples*.jsonl"):
    for l in open(path, errors="replace"):
        if '"cpu_ghz"' in l:
            try:
                v = json.loads(l)
            except ValueError:
                continue
            if v.get("cpu_ghz") and fresh <= ts(v["utc"]) < until:
                S.append((ts(v["utc"]), v["own"]["cpu_some"][1], v["cpu_ghz"]))
S.sort()
at, c, g = [s[0] for s in S], [0.0], [0.0]
for s in S:
    c.append(c[-1] + s[1])
    g.append(g[-1] + s[2])


def load(a, b):
    i, j = bisect.bisect_left(at, a), bisect.bisect_right(at, b)
    return ((c[j] - c[i]) / (j - i), (g[j] - g[i]) / (j - i)) if j > i else None


R = collections.defaultdict(list)
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l or '"check:' not in l:
            continue
        try:
            v = json.loads(l)
        except ValueError:
            continue
        if v.get("step") in STEPS and not v.get("code"):
            a, b = ts(v["t0"]), ts(v["t1"])
            q = load(a - 6, b + 6) if fresh <= a < b < until else None
            if q:
                R[v["step"]].append((a, b - a, *q))

form = lambda r, p: r[1] * r[3] ** p / (1 + r[2] / 12)


def scatter(by, p):
    out = []
    for rs in by.values():
        x = [form(r, p) for r in rs]
        m = st.median(x)
        out += [v / m for v in x]
    d = st.quantiles(out, n=10)
    return d[8] / d[0]


cells = collections.defaultdict(list)
for s in STEPS:
    for r in R[s]:
        cells[s, int(r[0] // 3600)].append(r[1])
pairs = []
for (s, h), now in sorted(cells.items()):
    before = cells.get((s, h - 1), [])
    if min(len(now), len(before)) >= 10:
        pairs.append((h, st.median(now) / st.median(before), load((h - 1) * 3600, h * 3600), load(h * 3600, h * 3600 + 3600)))
factor = lambda q, p: (1 + q[3][0] / 12) / (1 + q[2][0] / 12) * (q[2][1] / q[3][1]) ** p
off = lambda ps, p: [abs(math.log(q[1] / factor(q, p))) for q in ps]
if len(sys.argv) < 3:
    if len(pairs) < 20:
        sys.exit(f"{len(pairs)} pairs of hours, too few to tell")
    missed = [(q[1] * 2, factor(q, .5)) for q in pairs if q[1] * 2 > LINE]
    gone = sum(t >= 1.1 and (x / t <= LINE * 1.25 or t > TRUSTED) for x, t in missed)
    print(f"{len(pairs)} pairs of hours: OFF WITH SPEED OVER WITHOUT {st.mean(off(pairs, .5)) / st.mean(off(pairs, 0)):.3f}; "
          f"REAL DOUBLINGS EXCUSED {100 * gone / max(len(missed), 1):.0f} percent")
    sys.exit()
print(f"{len(S)} samples; runs", {s: len(R[s]) for s in STEPS})
hours = collections.defaultdict(list)
for s in STEPS:
    for r in R[s]:
        hours[int(r[0] // 3600)].append((s, r))
rng, keys, got = random.Random(1), sorted(hours), {p: [] for p in POWERS}
for _ in range(300):
    d = collections.defaultdict(list)
    for k in rng.choices(keys, k=len(keys)):
        for s, r in hours[k]:
            d[s].append(r)
    zero = scatter(d, 0)
    for p in POWERS:
        got[p].append(scatter(d, p) / zero)
print(f"scatter over {len(keys)} hours, and its 95 in 100 range over the stall's alone:")
for p in POWERS:
    x = sorted(got[p])
    print(f"  speed^{p}: {scatter(R, p):.2f} ({x[7]:.2f} to {x[292]:.2f} times)", *(f"{s[6:]} {scatter({s: R[s]}, p):.2f}" for s in STEPS))

print(f"an hour against the hour before, {len(pairs)} pairs: how far off the time is, median and 90th percentile, and the median's range over the stall's:")
byhour = collections.defaultdict(list)
for q in pairs:
    byhour[q[0]].append(q)
for p in POWERS:
    rng, rel = random.Random(1), []
    for _ in range(1000):
        d = [q for k in rng.choices(sorted(byhour), k=len(byhour)) for q in byhour[k]]
        rel.append(st.mean(off(d, p)) - st.mean(off(d, 0)))
    rel.sort()
    o = off(pairs, p)
    print(f"  speed^{p}: {math.exp(st.median(o)):.2f} and {math.exp(st.quantiles(o, n=10)[8]):.2f} times; mean {math.exp(st.mean(o)):.3f} ({math.exp(rel[25]):.3f} to {math.exp(rel[974]):.3f} times)")
print("past cases, a line at 1.5 times the hour before:")
for p in POWERS:
    for moves, differs in ((1.1, 1.25), (1.25, 1.25), (1.1, 1.5)):
        said = []
        for name, by in (("false", 1), ("x3", 3), ("x2", 2)):
            missed = [(q[1] * by, factor(q, p)) for q in pairs if q[1] * by > LINE]
            n = sum(t >= moves and (x / t <= LINE * differs or t > TRUSTED) for x, t in missed)
            said.append(f"{name} {n} of {len(missed)}")
        print(f"  speed^{p}, moved {moves}, scatter {differs}: excused", ", ".join(said))
