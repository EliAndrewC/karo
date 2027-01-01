"""Counts the rows of stop-timing.tsv that say their processor seconds (S3679).

Usage: python3 -I told.py <from, UTC>
WITHOUT: of the rows `(all)` and of a Stop's guards, those `make step-times` reads, from then on, the per cent with no processor seconds: the last column,
missing from the rows of a tree older than S3679. IMPOSSIBLE: those that say more than all cores have in their time, a tenth of a second given for
the kernel's count. STEPS TOLD: the steps `hook:*` other than a tool call's guard of which `make step-times` kept processor seconds on a day that began after then.
"""
import datetime, json, os, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
since = ts(sys.argv[1])
log = os.environ.get("GUARD_LOG_DIR") or os.path.expanduser("~/.claude/guard-log")
rows = none = over = 0
for name in ("stop-timing.1.tsv", "stop-timing.tsv"):
    try:
        text = open(os.path.join(log, name), errors="replace")
    except FileNotFoundError:
        continue
    for l in text:
        f = l.rstrip("\n").split("\t")
        if len(f) < 6 or "/" in f[2] or not (f[2] == "(all)" or f[1] in ("Stop", "SubagentStop")):
            continue
        try:
            if ts(f[0]) < since:
                continue
            secs = float(f[3])
        except ValueError:
            continue
        rows += 1
        if len(f) < 8:
            none += 1
        else:
            over += float(f[7]) > secs * os.cpu_count() + 0.1
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip()
told = set()
for l in open(root + "/karo-lane/step-times.jsonl", errors="replace"):
    if '"hook:' in l:
        v = json.loads(l)
        # a tool call's guard is `hook:<guard>:<event>`, counted apart
        if v["step"].startswith("hook:") and v["step"].count(":") == 1 and v.get("cpu") is not None and ts(v["day"] + "T00:00:00Z") >= since:
            told.add(v["step"])
print(f"{rows} rows; WITHOUT {100 * none // max(rows, 1)}, IMPOSSIBLE {over}, STEPS TOLD {len(told)}")
