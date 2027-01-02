# What S3789's move shows in the green test builds of the event logs since a moment: does lane_batch still compile on lane_tier's account?
# usage: look.py <from ISO>   prints three figures, each after fixed words
import glob, json, os, statistics, subprocess, sys

start = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
TIER, BATCH, BASE = "karo_gate_lane_tier", "karo_gate_lane_batch", "karo_gate_lane_base"
on_tier, tier, base = 0, 0, []
since = __import__("datetime").datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
for path in glob.glob(common + "/karo-events/*.jsonl"):
    if os.path.getmtime(path) < since:
        continue
    with open(path, encoding="utf-8", errors="replace") as lines:
        for line in lines:
            if '"units"' not in line or BASE not in line and TIER not in line:
                continue
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("step") != "build" or e.get("code") or e.get("t1", "") < start:
                continue
            libs = {u["crate"]: u for u in e["units"] if u.get("kind", "").startswith("lib-") and u.get("made") is not False}
            tier += TIER in libs
            on_tier += libs.get(BATCH, {}).get("why") == "dep " + TIER
            if BASE in libs and libs[BASE].get("secs") is not None:
                base.append(libs[BASE]["secs"])
print(f"builds that compiled lane_tier: {tier}")
print(f"of 100 of them, lane_batch compiled on its account: {100 * on_tier / (tier or 1):.1f}")
print(f"middle seconds of lane_base: {statistics.median(base) if base else 0:.2f}")
