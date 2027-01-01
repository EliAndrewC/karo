# Counts, from {start} on, the disk warnings: forecasts told again after one did not come true, short disks left unsaid, and all told.
import json, re, sys, pathlib, datetime, subprocess

common = pathlib.Path(subprocess.check_output(["git", "rev-parse", "--git-common-dir"], text=True).strip()).resolve()
at = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
start = at(sys.argv[1]) if sys.argv[1][:1] == "2" and "-" in sys.argv[1] else float(sys.argv[1])
rows = lambda n: [json.loads(l) for l in (common / "karo-lane" / n).read_text().splitlines() if l.strip()]
told = []
for line in rows("watchdog.jsonl"):
    for f in line.get("found") or []:
        m = re.match(r"watchdog: (the image|/tmp)\b.*? has ([0-9.]+) GB free(.*)", f.get("line", ""))
        if f.get("kind") == "disk-filling" and m:
            by = re.search(r"GB by (\S+Z) at this rate", m[3])
            told.append((at(line["utc"]), m[1], float(m[2]), by and at(by[1])))
again = sum(
    1
    for t, disk, free, by in told
    if t >= start and by and any(b and d == disk and b <= t < b + 86400 and free >= f for s, d, f, b in told if s < t)
)
unsaid = 0
for sweep in rows("disk-sweep.jsonl"):
    if "utc" not in sweep:
        continue
    t = at(sweep["utc"])
    if t < start:
        continue
    for key, disk, floor in (("free_after", "the image", 30), ("tmp_free_after", "/tmp", 20)):
        if key in sweep and sweep[key] / 1e9 < floor:
            unsaid += not any(d == disk and abs(s - t) <= 7200 for s, d, _, _ in told)
print(f"told again after an untrue forecast: {again}")
print(f"short disk left unsaid: {unsaid}")
print(f"disk warnings told: {sum(1 for t, *_ in told if t >= start)}")
