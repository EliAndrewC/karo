# What S3791's cuts show in the green test builds of the event logs since a moment: do land_run and checks still compile on the account of the crates they no longer name?
# usage: look.py <from ISO>   prints three figures, each after fixed words
import datetime, glob, json, os, statistics, subprocess, sys

start = sys.argv[1]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
PAIRS = [("karo_gate_land_run", "karo_gate_land_filing"), ("karo_gate_checks", "karo_gate_process_checks")]
lower, on_lower, upper = 0, 0, []
since = datetime.datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
for path in glob.glob(common + "/karo-events/*.jsonl"):
    if os.path.getmtime(path) < since:
        continue
    with open(path, encoding="utf-8", errors="replace") as lines:
        for line in lines:
            if '"units"' not in line:
                continue
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("step") != "build" or e.get("code") or e.get("t1", "") < start:
                continue
            libs = {u["crate"]: u for u in e["units"] if u.get("kind", "").startswith("lib-") and u.get("made") is not False}
            for over, under in PAIRS:
                lower += under in libs
                on_lower += libs.get(over, {}).get("why") == "dep " + under
                if libs.get(over, {}).get("secs") is not None:
                    upper.append(libs[over]["secs"])
print(f"compiles of the two lower crates: {lower}")
print(f"of 100 of them, the crate above compiled on its account: {100 * on_lower / (lower or 1):.1f}")
print(f"middle seconds of the two crates above: {statistics.median(upper) if upper else 0:.2f}")
