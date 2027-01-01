# Lays the mean power cap before and since each past look at a clock time beside the word it was given: what the rule of S3486 would have changed.
import bisect, glob, json, sys
from datetime import datetime
ts = lambda u: datetime.fromisoformat(u.replace("Z", "+00:00")).timestamp()
rows = []
for f in glob.glob(sys.argv[1] + "/mem-samples*.jsonl"):
    for l in open(f, errors="replace"):
        try:
            r = json.loads(l)
        except ValueError:
            continue
        if "cpu_limit_w" in r:
            rows.append((ts(r["utc"]), r["cpu_limit_w"]))
rows.sort()
at, sums = [r[0] for r in rows], [0.0]
for r in rows:
    sums.append(sums[-1] + r[1])
def mean(a, b):
    i, j = bisect.bisect_left(at, a), bisect.bisect_left(at, b)
    return (sums[j] - sums[i]) / (j - i) if j - i >= 30 else None
seen = changed = clocked = 0
for f in glob.glob("docs/process/*/measurements/looks.jsonl"):
    for l in open(f):
        r = json.loads(l)
        for name, v in (r.get("figures") or {}).items():
            if not v.get("clock") or v.get("stands") not in ("missed", "good", "damage"):
                continue
            clocked += 1
            start, now = ts(r["start"]), ts(r["utc"])
            a, b = mean(2 * start - now, start), mean(start, now)
            if not a or not b:
                continue
            seen += 1
            apart = b / a if max(a, b) / min(a, b) >= 1.1 else 1
            wrong = (v["stands"] != "good" and apart < 1) or (v["stands"] == "good" and apart > 1)
            if wrong:
                changed += 1
                print(r["task"], name, r["utc"], v["stands"], v.get("value"), f"{a:.1f} W to {b:.1f} W")
print(f"{clocked} clock figures judged by a look, {seen} with caps on record both sides, {changed} that the rule calls cannottell")
