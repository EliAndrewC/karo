"""Counts the lines of a crate's lint that say the bytes their programs wrote (S3708).

Usage: python3 -I told.py <from, UTC>
`Phase` lines of the step `lint` in every event log that ended from then on and say their processor seconds, so that a program ran. WITHOUT: the
per cent that say no `wrote`. ALONE: lint lines with `wrote` and no `cpu`, which one reading gives together. SAID: those that say both.
"""
import datetime, glob, json, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
since = ts(sys.argv[1])
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/karo-events"
ran = said = alone = 0
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l or '"lint"' not in l:
            continue
        try:
            v = json.loads(l)
            if v.get("ev") != "Phase" or v.get("step") != "lint" or ts(v["t1"]) < since:
                continue
        except (ValueError, KeyError, AttributeError):
            continue
        cpu, wrote = v.get("cpu") is not None, v.get("wrote") is not None
        ran += cpu
        said += cpu and wrote
        alone += wrote and not cpu
print(f"{ran} lines; WITHOUT {100 * (ran - said) // max(ran, 1)}, ALONE {alone}, SAID {said}")
