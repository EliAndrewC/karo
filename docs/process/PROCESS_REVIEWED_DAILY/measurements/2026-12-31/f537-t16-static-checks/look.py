#!/usr/bin/env python3
# How many lines of the kept days still hold all checks of make static as one step, and how many of its checks are a step of their own.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
import json, re, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
kept = sys.argv[2] if len(sys.argv) > 2 else git("--git-common-dir") + "/karo-lane/step-times.jsonl"
labels = re.findall(r'^\s*(?:if .*then )?step "([^"$]+)', open(git("--show-toplevel") + "/scripts/gates/static-run.sh").read(), re.M)
checks = {"-".join(re.findall(r"\w+", re.sub(r"(--\S+).*", r"\1", l))) for l in labels}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and not r["step"].startswith("make:")]
own = [r for r in rows if r["step"].split(":", 1)[1] in checks]
one = [r for r in rows if r["step"].endswith(":static")]
print("days with all checks as one step:", len(one))
print("checks that are a step of their own:", len({r["step"].split(":", 1)[1] for r in own}), "of", len(checks))
print(f"their lines: {sum(r['runs'] for r in own)}, {sum(r['total'] for r in own):.0f} s; as one step: {sum(r['runs'] for r in one)}, {sum(r['total'] for r in one):.0f} s")
