#!/usr/bin/env python3
# How many of the slow runs that the kept days name lie within the size their step was estimated to take, and how many such steps were judged.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import json, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
kept = sys.argv[2] if len(sys.argv) > 2 else git("--git-common-dir") + "/karo-lane/step-times.jsonl"
settings = git("--show-toplevel") + "/.settings/"
tops = dict(json.load(open(settings + "step-times.json"))["sizes"])
size = {r["step"]: tops[r["size"]] for r in json.load(open(settings + "step-estimates.json")) if r["size"] in tops}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and r["step"] in size]
named = [(r["step"], float(s.split(" s to ")[0])) for r in rows for s in r.get("slowest", []) if " s to " in s]
# a time is named to a tenth of a second
within = [(step, s) for step, s in named if s < size[step] - 0.05]
print("slow runs named:", len(named))
print("of them within their estimate:", len(within), *sorted({step for step, _ in within})[:8])
print("days of steps with an estimate:", len(rows))
