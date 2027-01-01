#!/usr/bin/env python3
# Of the daily runs that had the report on bugs, how many closed with a question of it unanswered or with the pile of open bugs judged against its own figure,
# and how many read it at all. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, pathlib, re, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
log = pathlib.Path(common, "karo-lane/process-review.jsonl")
rows = [json.loads(l) for l in log.read_text().splitlines() if l.strip()]
silent = against = read = 0
for first in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    of = [r for r in rows if r["run"] == first["run"]]
    answers = {k: v for r in of for k, v in (r.get("answers") or {}).items()}
    for report in (r for r in first["reports"] if r["name"] == "bugs"):
        if not any(r.get("closed") for r in of):
            continue
        said = [answers.get(i) for i in report["ids"]]
        read += any(said)
        silent += sum(not s for s in said)
        pile = re.search(r"open bugs: (\d+) seven days ago, (\d+) three days ago, (\d+) now", pathlib.Path(report["file"]).read_text())
        word = (answers.get("B1") or "").split(" ")[0]
        if pile and word in ("FINE", "WRONG"):
            week, late, now = map(int, pile.groups())
            against += (word == "WRONG") != any(now > was and (now - was) * 10 >= was for was in (week, late))
print("answers missing or against the figure:", silent + against)
print("runs that read it:", read)
