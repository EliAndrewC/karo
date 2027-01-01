#!/usr/bin/env python3
# Of the daily runs since a time: how many promotions over in their hours their report on promotions did not count, and how many such reports were made.
# ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, re, subprocess, sys

common = pathlib.Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip())
since = sys.argv[1] if len(sys.argv) > 1 else ""


def lines(at):
    return [json.loads(l) for l in at.read_text().splitlines() if l.strip()] if at.is_file() else []


spans = {}
for r in lines(common / "karo-lane/lane.jsonl"):
    name = r.get("id") or r.get("batch") or ""
    if r.get("event") == "snapshot" and name.startswith("check-"):
        spans.setdefault(name, [r["utc"], ""])
    elif name in spans and r.get("event") in ("moved", "promoted"):
        spans[name][1] = r["utc"]
missed = made = 0
for run in (r for r in lines(common / "karo-lane/process-review.jsonl") if r["n"] == 0 and r["run"] >= since):
    for told in (t for t in run["reports"] if t["name"] == "promotion"):
        said = re.search(r"Promotions (\S+) to (\S+): (\d+) reached develop", pathlib.Path(told["file"]).read_text())
        if said:
            lo, hi, count = said.groups()
            over = [n for n, (a, b) in spans.items() if b and a < hi and b <= hi and (a >= lo or b > lo)]
            made += 1
            missed += max(0, len(over) - int(count))
            print(run["run"], "counted", count, "of", len(over), "; spanned its start:", *[n for n in over if spans[n][0] < lo])
print("promotions in no report:", missed)
print("reports on promotions:", made)
