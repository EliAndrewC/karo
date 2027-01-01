#!/usr/bin/env python3
# How many of the slow tails that lose most print another figure, when asked by their own command, than the one a task on them is filed with.
# Run from the repository; it asks `make step-times` once and then once a tail.
import json, re, shlex, subprocess


def run(*words):
    return subprocess.run(words, capture_output=True, text=True).stdout


flags = [json.loads(l[5:]) for l in run("make", "step-times", "TEXT=1").splitlines() if l.startswith("FLAG ")]
tails = sorted((f for f in flags if f["flag"] == "tail"), key=lambda f: -f["loss_s"])[:20]
differ = 0
for f in tails:
    said = re.search(r"^NUMBER (\S+) VARIES (\S+)", run(*shlex.split(f["by"])), re.M)
    now, varies = (float(said[1]), float(said[2])) if said else (None, None)
    apart = now is None or abs(now - f["loss_s"]) > 0.01
    differ += apart
    helped = now is not None and f["loss_s"] - now > varies
    print(f["step"], "filed", f["loss_s"], "asked", now, "varies", varies, "called a help" if helped else "")
print("tails asked:", len(tails))
print("tails with another figure:", differ)
