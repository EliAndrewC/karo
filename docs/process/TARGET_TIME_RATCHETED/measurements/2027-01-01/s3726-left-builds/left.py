# counts build lines that ran on past their tree's release, and those named for another task than held the tree as they began
import datetime, glob, json, re, sys

since = sys.argv[1] if len(sys.argv) > 1 else "2027-01-01T00:00:00Z"
common = sys.argv[2] if len(sys.argv) > 2 else "/karo/.git"


def rows(path):
    for line in open(path, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            pass


pool = sorted((r["utc"], r["event"], r["tree"], r.get("detail", "")) for r in rows(common + "/builder-pool.log") if r.get("event") in ("take", "make", "release"))
past, wrong = 0, 0
for log in glob.glob(common + "/karo-events/*.jsonl"):
    for r in rows(log):
        if r.get("ev") != "Phase" or not r.get("name", "").startswith("placed-cargo") or r.get("t0", "") < since:
            continue
        t0, t1, tree = r["t0"][:19] + "Z", r["t1"][:19] + "Z", r.get("clone")
        # a build ended by the release writes its line just after it
        late = (datetime.datetime.fromisoformat(t1[:19]) - datetime.timedelta(minutes=2)).isoformat() + "Z"
        before = [p for p in pool if p[2] == tree and p[0] <= t0]
        if not before or before[-1][1] == "release":
            continue
        if any(p[2] == tree and p[1] == "release" and t0 < p[0] < late for p in pool):
            past += 1
            if r.get("task") and r["task"] not in re.findall(r"T\d+|S\d+", before[-1][3]):
                wrong += 1
print("RAN-PAST-RELEASE", past)
print("NAMED-ANOTHERS", wrong)
