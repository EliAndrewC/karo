# Counts the queues of page sessions since a moment whose runner ended before ALL DONE, those of them no watchdog line named, and those named that went on by themselves.
import datetime, glob, json, os, re, sys

START = datetime.datetime.strptime(sys.argv[1], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc).timestamp()
NOW = datetime.datetime.now(datetime.timezone.utc).timestamp()
LATE = 600  # a minute's silence, a check's minute and the session's own minute of quiet, with room
COMMONS = ("/karo/.git", "/diagram/.git")

named = {}
for common in COMMONS:
    try:
        lines = open(common + "/karo-lane/watchdog.jsonl", errors="replace").read().splitlines()
    except OSError:
        continue
    for l in lines:
        if '"page-queue"' not in l:
            continue
        l = json.loads(l)
        if l.get("event") == "wake" and l["t"] >= START:
            for f in l["found"]:
                if f["kind"] == "page-queue":
                    named.setdefault(f["evidence"]["queue"], []).append(l["t"])
running = set()
for p in glob.glob("/proc/[0-9]*/cmdline"):
    try:
        running |= {os.path.basename(a) for a in open(p, errors="replace").read().split("\0") if "/run-" in a}
    except OSError:
        pass
gone = unnamed = went_on = queues = 0
for common in COMMONS:
    for log in glob.glob(common + "/page-sessions/run-*.log"):
        wrote, name = os.path.getmtime(log), os.path.basename(log)
        if wrote < START:
            continue
        queues += 1
        over = re.search(r"^ALL DONE", open(log, errors="replace").read(), re.M)
        if not over and name not in running and NOW - wrote > LATE:
            gone += 1
            unnamed += name not in named
            print("gone", name, datetime.datetime.fromtimestamp(wrote, datetime.timezone.utc).isoformat()[:16])
        # past the time a STOP and the filing it leads to take
        went_on += any(wrote - t > 1800 for t in named.get(name, []))
print(f"queues: {queues}")
print(f"gone before ALL DONE: {gone}")
print(f"of them named by no line: {unnamed}")
print(f"named that went on by themselves: {went_on}")
print(f"named: {len(named)}")
