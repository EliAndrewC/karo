# Counts, in the kept looks since a time, the finished tasks that lay outside the designated work between two builders, and those of them told as lost.
import calendar
import json
import subprocess
import sys
import time
from pathlib import Path


def at(utc):
    return calendar.timegm(time.strptime(utc[:19], "%Y-%m-%dT%H:%M:%S"))


def names(said):
    key, out = "", []
    for w in (said or "").replace(",", " ").split():
        if w.isdigit() or w in ("standalone", "main"):
            key = w
        else:
            out.append(f"{key} {w}")
    return out


since = sys.argv[1]
common = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
told, means = {}, []
for line in (common / "karo-lane/pace.jsonl").read_text(errors="replace").splitlines():
    v = json.loads(line)
    if v.get("utc", "") >= since and v.get("tasks"):
        means.append((v["utc"], [t["task"] for t in v["tasks"]]))
        for t in v["tasks"]:
            for n in names(t["task"]):
                told[n] = (t["task"], t["figures"].get("held-off-min", 0), t["figures"].get("between-builders-min", 0))
stood, briefs, left, lay = [], {}, {}, {}
for line in (common / "builder-pool.log").read_text(errors="replace").splitlines():
    if not any(f'"{e}"' in line for e in ("designated", "done", "release", "light-back", "brief")):
        continue
    try:
        v = json.loads(line)
    except ValueError:
        # a line of the log cut short
        continue
    event, t, its = v.get("event"), at(v["utc"]), names(v.get("detail"))
    if event == "designated":
        if v["what"] == "ended":
            stood[-1][1] = t
            continue
        if not stood or stood[-1][1] < float("inf"):
            stood.append([t, float("inf"), {}])
        for n in v["detail"].split(", "):
            stood[-1][2].setdefault(n, t)
    elif event in ("done", "release", "light-back"):
        for n in its:
            left.setdefault(n, t)
    elif event == "brief":
        why = v.get("designated")
        for n in its:
            a = left.pop(n, None)
            if n in told and a is not None and not v.get("repair"):
                for start, end, named in stood:
                    inside = [w for s, w in briefs.get(n, []) if start <= s <= a and w not in (None, "outside")]
                    joined = min((s for k, s in named.items() if any(k in (x, x.split()[0]) for x in its)), default=None)
                    if inside or (joined is None and t < end and why != "outside"):
                        # in already, or from a time that this count leaves untold
                        continue
                    lay[n] = lay.get(n, 0) + max(0, min(t, end, joined or t) - max(a, start)) / 60
            if not v.get("repair"):
                briefs.setdefault(n, []).append((t, why))
lay = {n: m for n, m in lay.items() if m > 5}
lost = {n: (round(m), *told[n][1:]) for n, m in lay.items() if told[n][1] + 5 < m and told[n][2] > 5}
for utc, tasks in means:
    was = [next((told[n][2] for n in names(t) if n in told), 0) for t in tasks]
    now = [max(0, w - max((lay.get(n, 0) for n in names(t) if n in lost), default=0)) for t, w in zip(tasks, was)]
    print(f"{utc}: {len(tasks)} tasks, {sum(was) / len(was):.1f} min a task, {sum(now) / len(now):.1f} without the time outside")
print("outside, held off, lost:", lost)
print(f"OUTSIDE-AS-LOST {len(lost)}")
print(f"LAY-OUTSIDE {len(lay)}")
