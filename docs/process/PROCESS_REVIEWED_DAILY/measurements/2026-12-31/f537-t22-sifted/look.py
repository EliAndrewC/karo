#!/usr/bin/env python3
# The most steps that the cheap reader called wrong in one daily run, the largest share of the flagged loss that nobody was asked of, and the runs
# that left small steps out. ARGS: the time to count from (ISO UTC); none is from the first run.
import json, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
since = sys.argv[1] if len(sys.argv) > 1 else ""
rows = [json.loads(l) for l in open(common + "/karo-lane/process-review.jsonl") if l.strip()]
most, share, sifted = 0, 0.0, 0
for first in (r for r in rows if r["n"] == 0 and r["run"] >= since):
    steps = [i for i in first["items"] if not i.get("line")]
    answers = {k: v for r in rows if r["run"] == first["run"] for k, v in (r.get("answers") or {}).items()}
    most = max(most, sum(answers.get(i.get("id"), "").startswith("WRONG") for i in steps))
    loss = sum(i["loss_s"] for i in steps)
    share = max(share, 100 * sum(i["loss_s"] for i in steps if "id" not in i) / loss if loss else 0)
    sifted += any("least" in r for r in first["reports"])
print("steps called wrong in one run:", most)
print(f"loss in 100 nobody was asked of: {share:.1f}")
print("runs sifted:", sifted)
