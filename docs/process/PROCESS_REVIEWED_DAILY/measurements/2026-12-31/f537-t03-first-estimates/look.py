#!/usr/bin/env python3
# The three figures of the look at the blind estimates: the share of the last seven days' step time that has one, the sizes that moved with
# nothing written beside them on what more the step accomplishes, and the estimates given since the first pass.
# look.py [now, UTC]: run from the root of the repository
import datetime, glob, json, os, re, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
now = (sys.argv[1] if len(sys.argv) > 1 else datetime.datetime.now(datetime.timezone.utc).isoformat())[:16]
rows = {r["step"]: r for r in json.load(open(".settings/step-estimates.json"))}
first = {}
for path in glob.glob(here + "/estimate-replies/*"):
    for line in open(path):
        m = re.match(r"\s*`?([^`|]+?)`?\s*\|\s*`?([^`|]+?)`?\s*\|", line)
        if m:
            first[m[1]] = m[2]
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
with tempfile.TemporaryDirectory() as out:
    subprocess.run([sys.executable, here + "/steps.py", common, os.path.expanduser("~/.claude/guard-log"), now, "7", out, ".", "2026-12-29T19:00"], check=True, stdout=subprocess.DEVNULL)
    times = [l.split("\t")[:3] for l in list(open(out + "/steps.tsv"))[1:]]
times = [(s, int(t)) for s, _, t in times if not s.startswith("test:")]  # the same seconds as the `<command>:test` steps
print(f"share of the step time with an estimate: {100 * sum(t for s, t in times if s in rows) / sum(t for _, t in times):.1f}")
print("sizes moved with nothing more accomplished beside them:", sum(s in rows and rows[s]["size"] != z and not rows[s]["raised"] for s, z in first.items()))
print("estimates given since the first pass:", sum(s not in first for s in rows))
