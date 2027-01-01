#!/usr/bin/env python3
# How many of the slow runs that the kept days name took less than their step's estimate times their crates, so that they were passed over before F537.T30; and how many took less than the limit that grows by the setting `grows`.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import fnmatch, glob, json, re, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
common = git("--git-common-dir")
kept = sys.argv[2] if len(sys.argv) > 2 else common + "/karo-lane/step-times.jsonl"
settings = git("--show-toplevel") + "/.settings/"
limits = json.load(open(settings + "step-times.json"))
tops = dict(limits["sizes"])
holds = lambda per: next((n for form, (field, n) in limits["events"]["amounts"].items() if field == "crates" and fnmatch.fnmatchcase(per, form)), None)
# a stage of the lane and a tool build have no run that the logs' lines name
top = {r["step"]: (tops[r["size"]], holds(r["per"])) for r in json.load(open(settings + "step-estimates.json")) if holds(r["per"]) and not r["step"].startswith("promotion:")}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and r["step"] in top]
named = [(r["step"], *re.match(r"([\d.]+) s to (\S+)(?: \(run (.+)\))?", s).groups()) for r in rows for s in r.get("slowest", [])]
ids = {run for *_, run in named if run}
logs = glob.glob(common + "/karo-events/*.jsonl")
lines = subprocess.run(["grep", "-hF", "-f", "-", *logs], input="\n".join(ids), capture_output=True, text=True).stdout if ids else ""
# a command is of all its run's crates, a step of those on its own line, found by the second it ended in
crates = {}
for line in lines.splitlines():
    try:
        r = json.loads(line)
    except ValueError:
        continue
    run = str(r.get("run"))
    if run in ids and isinstance(r.get("crates"), list):
        own = f"{r.get('make')}:{r.get('step')}", str(r.get("t"))[:19]
        for key in ((run, "make"), (run, *own)):
            crates[key] = max(crates.get(key, 0), len(r["crates"]))
of = lambda step, to, run: crates.get((run, "make") if step.startswith("make:") else (run, step, to[:19]))
counted = [(step, float(s), of(step, to, run)) for step, s, to, run in named if of(step, to, run)]
limit = lambda step, n, grows: top[step][0] * max(n / top[step][1], 1) ** grows
# a time is named to a tenth of a second
within = [(step, s, n) for step, s, n in counted if s < limit(step, n, limits["grows"]["crates"]) - 0.05]
passed = [(step, s, n) for step, s, n in counted if s < limit(step, n, 1) - 0.05 and (step, s, n) not in within]
print("slow runs named:", len(named), "- with their crates known:", len(counted))
print("of them within their limit:", len(within), *within[:6])
print("of them passed over before:", len(passed), *passed[:6])
print("runs of these steps:", sum(r["runs"] for r in rows))
