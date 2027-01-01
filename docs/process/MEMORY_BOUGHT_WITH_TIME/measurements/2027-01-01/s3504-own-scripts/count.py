# Counts what S3504's bound does since a time: `count.py <since> past` the python and node processes seen past 1.1 GiB a day, in the memory
# samples; `told` the agents told that their script met its bound; `stuck` the trees told so more than 3 times in one day.
import collections, glob, json, os, subprocess, sys
from datetime import datetime, timezone

since, what = sys.argv[1], sys.argv[2]
days = max((datetime.now(timezone.utc) - datetime.fromisoformat(since.replace("Z", "+00:00"))).total_seconds() / 86400, 1 / 24)
if what == "past":
    git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
    seen = {}
    for path in glob.glob(git + "/karo-events/samples/mem-samples*.jsonl"):
        for line in open(path, errors="replace"):
            try:
                r = json.loads(line)
            except ValueError:
                continue
            # a saved script that `make look-script` runs has a wider bound
            if r["utc"] >= since and (r.get("top") or "").startswith(("python", "node")) and "/measurements/" not in r.get("top_args", ""):
                key = r["top_pid"], r["utc"][:10]
                seen[key] = max(seen.get(key, 0), r["top_rss"])
    print(f"SCRIPTS PAST THE BOUND A DAY {sum(v > 1.1 * 2**30 for v in seen.values()) / days:.1f} of {len(seen) / days:.1f} that were the largest process")
else:
    told = collections.Counter()
    for line in open(os.path.expanduser("~/.claude/guard-log/guard-log-index.v1.jsonl"), errors="replace"):
        if "own-script-bound" in line:
            r = json.loads(line)
            if r["u"] >= since:
                told[r["u"][:10], r["l"].split("own-script-bound")[1].split()[0]] += 1
    if what == "told":
        print(f"TOLD OF THE BOUND {sum(told.values())}")
    else:
        print(f"TREES TOLD MORE THAN 3 TIMES A DAY {sum(n > 3 for n in told.values())}")
