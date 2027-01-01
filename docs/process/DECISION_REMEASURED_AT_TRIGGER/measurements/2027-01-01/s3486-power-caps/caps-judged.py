# Counts, since a time, what S3486 is looked at by: looks that let a time stand against the power cap, low-cap notices given at night, and looks that held a cap.
import glob, json, os, subprocess, sys
from datetime import datetime, timedelta

def at(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00"))

def rows(path):
    for line in open(path, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            pass

since = at(sys.argv[1])
crossed = capped = night = 0
for path in glob.glob("docs/process/*/measurements/looks.jsonl"):
    for r in rows(path):
        if at(r["utc"]) < since:
            continue
        for f in (r.get("figures") or {}).values():
            load = f.get("load") or {}
            capped += "watts" in (load.get("now") or {})
            times = load.get("cap_times")
            if not times or r.get("look", 1) >= 3:
                continue
            # past a line it must stay under, or under one it must stay over
            up = "above" in f
            crossed += f.get("stands") == "missed" and (times < 1) == up
            crossed += f.get("stands") == "good" and (times > 1) == up
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
log = os.path.join(common, "karo-lane", "watchdog.jsonl")
for r in rows(log) if os.path.exists(log) else []:
    if r.get("event") != "wake" or at(r["utc"]) < since:
        continue
    if any(f.get("kind") == "low-power-cap" for f in r.get("found") or []):
        night += (at(r["utc"]) - timedelta(hours=5)).hour < 8
print(f"CROSSED {crossed} NIGHT {night} CAPPED {capped}")
