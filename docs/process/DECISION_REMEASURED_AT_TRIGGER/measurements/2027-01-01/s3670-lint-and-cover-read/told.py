"""Counts the lines of a crate's lint and of its coverage report's reading that say their processor seconds (S3670).

Usage: python3 -I told.py <from, UTC>
Green `Phase` lines of the steps `lint` and `cover-read` in every event log that ended from then on. WITHOUT: the per cent that say no `cpu`, or, of a
lint, no `worked`, by which a step's kind is told. IMPOSSIBLE: those that say more than all cores have in their span, a tenth of a second given for
the kernel's count. SAID: those that say theirs.
"""
import datetime, glob, json, os, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
since = ts(sys.argv[1])
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/karo-events"
rows = none = over = 0
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l or not ('"lint"' in l or '"cover-read"' in l):
            continue
        try:
            v = json.loads(l)
            a, b = ts(v["t0"]), ts(v["t1"])
        except (ValueError, KeyError, AttributeError):
            continue
        if v.get("ev") != "Phase" or v.get("step") not in ("lint", "cover-read") or v.get("code") or b < since:
            continue
        rows += 1
        cpu = v.get("cpu")
        none += cpu is None or v["step"] == "lint" and v.get("worked") is None
        over += cpu is not None and cpu > (b - a) * os.cpu_count() + 0.1
print(f"{rows} lines; WITHOUT {100 * none // max(rows, 1)}, IMPOSSIBLE {over}, SAID {rows - none}")
