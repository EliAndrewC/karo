# Counts the develop standstill alarms said, those said over a check in test that ran green, and long red standstills with none.
import json, sys, datetime

LANE = "/karo/.git/karo-lane/"


def when(s):
    return datetime.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc).timestamp()


def read(name):
    for line in open(LANE + name, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            pass


start = when(sys.argv[1])
lane = [l for l in read("lane.jsonl") if l.get("tier") == "check" and l.get("event") in ("snapshot", "run", "moved")]
for l in lane:
    l["at"] = when(l["utc"])
moves = [l["at"] for l in lane if l["event"] == "moved"]
alarms = []
for l in read("watchdog.jsonl"):
    for f in l.get("found") or []:
        if l.get("event") == "wake" and f.get("kind") == "develop-unmoved" and when(l["utc"]) >= start:
            alarms.append((when(l["utc"]), when(f["evidence"]["since"])))
false = 0
for at, since in alarms:
    begun = [l for l in lane if l["event"] == "snapshot" and since <= l["at"] <= at]
    if not begun or begun[-1]["at"] - since >= 1800:
        continue
    ends = [l for l in lane if l["event"] == "run" and l["at"] >= since]
    mine = [l for l in ends if l["id"] == begun[-1]["id"] and l["at"] >= begun[-1]["at"]]
    red_before = any(l.get("red") or l.get("code") for l in ends if l["at"] <= at)
    if not red_before and mine and not (mine[0].get("red") or mine[0].get("code")):
        false += 1
unsaid = 0
for a, b in zip(moves, moves[1:]):
    if a < start or b - a <= 5400:
        continue
    red = any(l["event"] == "run" and l.get("red") and a < l["at"] < b for l in lane)
    if red and not any(a <= at <= b for at, _ in alarms):
        unsaid += 1
print(f"alarms over a healthy check: {false}")
print(f"red standstills over 90 minutes with no alarm: {unsaid}")
print(f"alarms said: {len(alarms)}")
