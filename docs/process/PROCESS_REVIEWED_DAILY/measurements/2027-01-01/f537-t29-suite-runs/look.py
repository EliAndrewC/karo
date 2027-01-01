#!/usr/bin/env python3
# How many of the slow runs that the kept days name, of promotion's checks as a whole, were runs of hook suites held to the time of a changed crate, or to less than that of their own suites.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import glob, json, re, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
common = git("--git-common-dir")
kept = sys.argv[2] if len(sys.argv) > 2 else common + "/karo-lane/step-times.jsonl"
settings = git("--show-toplevel") + "/.settings/"
limits = json.load(open(settings + "step-times.json"))
tops = dict(limits["sizes"])
MIXED, OWN = "check-tier:run", "check-tier:run-of-suites"
# written out here and not read from the settings, so that a fault of those shows
OF_SUITES = {"suite", "suite-checks", "suite-pick", "guard-cases"}
top = {r["step"]: tops[r["size"]] for r in json.load(open(settings + "step-estimates.json"))}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and r["step"] in (MIXED, OWN)]
named = [(r["step"], *re.match(r"([\d.]+) s to (\S+) \(run (.+)\)", s).groups()) for r in rows for s in r.get("slowest", [])]
runs = "|".join(sorted({run for *_, run in named}))
found = subprocess.run(["grep", "-hE", f'"make":"check-tier".*"run":({runs}),', *glob.glob(common + "/karo-events/*.jsonl")], capture_output=True, text=True).stdout if named else ""
lines = [json.loads(l) for l in found.splitlines() if l.endswith("}")]
wrong, of_suites = [], 0
for step, secs, to, run in named:
    # a run's number comes again within days, so its lines are those within the time of its whole
    of = [r for r in lines if str(r["run"]) == run]
    wholes = [w for w in of if w["step"] == "run" and w["t1"][:19] == to[:19]]
    of = [r for r in of if any(w["t0"] <= r["t0"] and r["t1"] <= w["t1"] for w in wholes)]
    if not any(r["step"] in OF_SUITES for r in of):
        continue
    of_suites += 1
    n = max(len({r["name"] for r in of if r["step"] == "suite"}), 1)
    # a time is named to a tenth of a second
    if step == MIXED or step in top and float(secs) < top[step] * n ** limits["grows"]["suites"] - 0.05:
        wrong.append((step, float(secs), n, run))
print("slow runs named:", len(named), "- of hook suites:", of_suites)
print("of them held to the wrong time:", len(wrong), *wrong[:8])
print("runs of suites told apart:", sum(r["runs"] for r in rows if r["step"] == OWN))
