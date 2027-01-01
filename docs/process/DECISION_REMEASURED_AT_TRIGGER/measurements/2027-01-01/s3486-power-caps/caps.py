# Finds how the processor's speed goes with its power cap, and how often two windows side by side stood at caps that differ, from the sampler's lines.
import glob, json, sys, statistics as st
from datetime import datetime
rows = []
for f in glob.glob(sys.argv[1] + "/mem-samples*.jsonl"):
    for l in open(f, errors="replace"):
        try:
            r = json.loads(l)
        except ValueError:
            continue
        if "cpu_limit_w" in r and "cpu_ghz" in r:
            at = datetime.fromisoformat(r["utc"].replace("Z", "+00:00")).timestamp()
            rows.append((at, r["cpu_limit_w"], r["cpu_ghz"], r.get("load1", 0), bool(r.get("held")) or r.get("rustc", 0) > 0))
rows.sort()
print(len(rows), "samples hold a cap,", datetime.utcfromtimestamp(rows[0][0]), "to", datetime.utcfromtimestamp(rows[-1][0]))
print("cap W | samples | median GHz, load over 40")
by = {}
for r in rows:
    by.setdefault(round(r[1] * 2) / 2, []).append(r)
for w in sorted(by):
    busy = [r[2] for r in by[w] if r[3] > 40]
    if len(by[w]) >= 50:
        print(w, len(by[w]), round(st.median(busy), 2) if busy else "-")
for hours in (2, 4, 12):
    s = hours * 3600
    win = {}
    for r in rows:
        if r[4]:
            win.setdefault(int(r[0] // s), []).append(r[1])
    mean = {k: st.mean(v) for k, v in win.items() if len(v) >= 60}
    pairs = [(mean[k], mean[k + 1]) for k in mean if k + 1 in mean]
    for line in (1.02, 1.05, 1.1, 1.25):
        n = sum(max(a, b) / min(a, b) >= line for a, b in pairs)
        print(f"{hours} h windows: {n} of {len(pairs)} neighbors at mean caps {line} times apart or more")
# how many low-cap stretches each length and share tells of, over again after an hour without one
for length in (600, 1200, 2400):
    for share in (0.6, 0.8, 0.95):
        said, last, i = [], -1e9, 0
        for j, r in enumerate(rows):
            while rows[i][0] <= r[0] - length:
                i += 1
            w = rows[i:j + 1]
            if j % 6 or len(w) * 20 < length:
                continue
            if sum(x[1] <= 20 for x in w) >= share * len(w) and sum(x[4] for x in w) * 2 >= len(w):
                if r[0] - last > 3600:
                    said.append(datetime.utcfromtimestamp(r[0]).strftime("%d %H:%MZ"))
                last = r[0]
        print(f"20 W or less for {length // 60} min, {share} of the samples: {len(said)}: {', '.join(said)}")
