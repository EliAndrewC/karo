#!/usr/bin/env python3
# How many of the slow runs that the kept days name, of the commands whose own line counts no crates, lie within their estimate by the crates their steps worked on.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import collections, glob, json, re, subprocess, sys
from datetime import datetime

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
common = git("--git-common-dir")
kept = sys.argv[2] if len(sys.argv) > 2 else common + "/karo-lane/step-times.jsonl"
at = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
settings = git("--show-toplevel") + "/.settings/"
limits = json.load(open(settings + "step-times.json"))
tops, works = dict(limits["sizes"]), ("test", "lint", "cover-run")
steps = {"promotion:rust-changed": "check-tier", "static:run": "static", "promotion-fix:run": "promotion-fix", "make:promotion-fix": "promotion-fix"}
top = {r["step"]: tops[r["size"]] for r in json.load(open(settings + "step-estimates.json")) if r["step"] in steps}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and r["step"] in steps]
named = [(r["step"], *re.match(r"([\d.]+) s to (\S+)(?: \(run (.+)\))?", s).groups()) for r in rows for s in r.get("slowest", [])]
lane = {}
for l in open(common + "/karo-lane/lane.jsonl") if named else ():
    if '"event":"run"' in l:
        r = json.loads(l)
        lane[str(r.get("id")), r["utc"]] = r
days = "|".join(sorted({to[:10] for _, _, to, _ in named}))
found = subprocess.run(["grep", "-hE", f'"ev":"Phase".*"t1":"({days})', *glob.glob(common + "/karo-events/*.jsonl")], capture_output=True, text=True).stdout if named else ""
lines = collections.defaultdict(list)
for l in found.splitlines():
    try:
        r = json.loads(l)
    except ValueError:
        continue
    if r.get("make") in steps.values():
        lines[r["make"]].append(r)


def crates(step, secs, to, run):
    make, end = steps[step], at(to)
    if step.startswith("promotion:"):
        row = lane.get((run, to), {})
        make = "promotion-fix" if "repair" in row else make
        start = end - row.get("minutes", 0) * 60
        of = [r for r in lines[make] if at(r["t0"]) >= start and at(r["t1"]) <= end + 1]
    else:
        # a run's number comes again within days, so its lines are those within the time of its whole
        wholes = [r for r in lines[make] if r["step"] == "run"]
        if step.startswith("make:"):
            wholes = [w for w in wholes if at(w["t0"]) <= end and at(w["t1"]) >= end - float(secs)]
        else:
            wholes = [w for w in wholes if str(w.get("run")) == run and w["t1"][:19] == to[:19]]
        own = lambda r, w: (r["clone"], r.get("run")) == (w["clone"], w.get("run")) and w["t0"] <= r["t0"] and r["t1"] <= w["t1"]
        of = [r for w in wholes for r in lines[make] if own(r, w)]
    return len({c for r in of if r["step"] in works for c in r.get("crates", [])})


counted = [(step, float(s), n) for step, s, to, run in named if (n := crates(step, s, to, run))]
# a time is named to a tenth of a second
within = [(step, s, n) for step, s, n in counted if s < top[step] * max(n / 2, 1) ** limits["grows"]["crates"] - 0.05]
print("slow runs named:", len(named), "- with their crates known:", len(counted), "- of more than two:", sum(n > 2 for _, _, n in counted))
print("of them within their estimate:", len(within), *within[:6])
print("runs of these steps:", sum(r["runs"] for r in rows))
