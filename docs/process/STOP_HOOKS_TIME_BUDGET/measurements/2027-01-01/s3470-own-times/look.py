# Replays the kept hook times through the watchdog's rule, by 3 s for every hook and by each hook's own expected time, and counts the causes each would file.
# usage: look.py <tree> <stop-timing.tsv> <events dir> <memory samples>
import sys, json, glob, os, collections, calendar, time
tree, tsv, events, samples = sys.argv[1:5]
tops = dict(json.load(open(tree + "/.settings/step-times.json"))["sizes"])
size = {r["step"]: tops[r["size"]] for r in json.load(open(tree + "/.settings/step-estimates.json")) if r["size"] in tops}
ep = lambda s: calendar.timegm(time.strptime(s[:19], "%Y-%m-%dT%H:%M:%S"))
TIMES, GAP, FLAT, DAY = 3, 1, 3.0, 86400
bar = lambda e: max(TIMES * e, e + GAP)
runs = []
for l in open(tsv):
    f = l.rstrip("\n").split("\t")
    try: s = float(f[3])
    except (ValueError, IndexError): continue
    k = (f[0], f[1], f[4], (f + [""] * 3)[5], (f + [""] * 3)[6])
    if runs and runs[-1][0] == k: runs[-1][1].append((f[2], s))
    else: runs.append((k, [(f[2], s)]))
out, hidden = [], 0
for (utc, ev, sid, _, tool), steps in runs:
    g = [x for x in steps if "/" not in x[0] and "(" not in x[0]]
    waited = collections.Counter()
    for n, s in steps:
        if n.endswith("/waited"): waited[n.split("/")[0]] += s
    whole = next((s for n, s in steps if n == "(all)"), sum(s for _, s in g)) - sum(waited.values())
    own = [(n, s - waited[n]) for n, s in g]
    n, s = max(own, key=lambda x: x[1]) if own else ("no one guard", 0)
    on = ev + (" of " + tool if tool else "")
    past = [x for x in own if 'hook:' + x[0] in size and x[1] > bar(size['hook:' + x[0]])]
    worst = max(past, key=lambda x: x[1]) if past else None
    hidden += whole <= (bar(size['hook:' + ev]) if 'hook:' + ev in size else FLAT) and worst is not None and worst[0] != n
    out.append((ep(utc), on, n, s, whole, worst, size.get("hook:" + ev), sid))
mem = []
for l in open(samples):
    try: r = json.loads(l); m = lambda k: max((r.get(p) or {}).get(k, [0])[0] for p in ("host", "own")); mem.append((ep(r["utc"]), m("io_full") / 30, m("mem_full") / 10))
    except (ValueError, KeyError): pass
mem.sort(); import bisect; at = [m[0] for m in mem]
def stalled(t, secs):
    w = [max(m[1:]) for m in mem[bisect.bisect_left(at, t - secs):bisect.bisect_right(at, t + 10)]]
    return bool(w) and max(w) >= 1
first, last = out[0][0], out[-1][0]
count = collections.Counter()
for p in glob.glob(events + "/*.jsonl"):
    if os.path.getmtime(p) < first: continue
    for l in open(p, errors="replace"):
        if l[6:25] < time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(first)) or '"ev":' not in l: continue
        try: r = json.loads(l); t = ep(r["t"])
        except (ValueError, KeyError): continue
        if r.get("ev"): count[((last - t) // DAY, r["ev"] + (" of " + r["tool"] if r.get("tool") else ""))] += 1
days = int((last - first) // DAY)
print(f"{len(out)} runs of a hook with a row, {time.strftime('%FT%TZ', time.gmtime(first))} to {time.strftime('%FT%TZ', time.gmtime(last))}; whole days read: {days}")
# each rule gives the cause and the seconds of a slow run, None for one in time
def flat(r): return (r[2], r[4]) if r[4] > FLAT else None
def own(r):  # the whole past its event's bar, 3 s where the event has no estimate; else the slowest of the guards past their own
    return (r[2], r[4]) if r[4] > (bar(r[6]) if r[6] else FLAT) else r[5]
for name, rule in (("3 s", flat), ("own", own)):
    for d in range(days):
        c, st = collections.defaultdict(list), 0
        for r in out:
            if (last - r[0]) // DAY == d and (s := rule(r)):
                if stalled(r[0], s[1]): st += 1
                else: c[(r[1], s[0])].append(s[1])
        filed = {}
        for k, rs in c.items():
            n, lost = count[(d, k[0])], sum(rs)
            if len(rs) >= 3 and (lost >= 200 or (n and len(rs) >= .05 * n)): filed[k] = (len(rs), n, round(lost), round(max(rs), 1))
        slow = sum(map(len, c.values()))
        print(f"{name}: {d} day(s) back: {slow} slow runs, {st} more in a stall, {len(c)} causes, {len(filed)} filed, {len({k[1] for k in filed})} hooks")
        for k, v in sorted(filed.items(), key=lambda x: -x[1][2]): print("    ", *k, v, "no estimate" if size.get("hook:" + k[1]) is None and size.get("hook:" + k[0]) is None else "")
p = [r for r in out if r[1] == "UserPromptSubmit"]
for s in (2.1, 3, 5, 7, 10): print(f"prompts past {s} s: {sum(r[4] > s for r in p)} of {len(p)}, outside a stall {sum(r[4] > s and not stalled(r[0], r[4]) for r in p)}")
print("prompts past 2.1 s:", sorted((round(r[4],1) for r in p if r[4] > 2.1), reverse=True)[:20])
print(f"runs in time as a whole where a guard other than the slowest is past its bar: {hidden}")
