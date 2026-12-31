#!/usr/bin/env python3
# Of the readings agents gave the looks' figures: how many S3199 would have spared, and how many misses it would have lost.
# python3 -I past.py. A reading that found no miss is a case of the fault; it is spared where it was the first look's, or where the figure's
# words name a script or a make target, which can now be its command. A miss is sound; it is lost where only the first look's reading found
# it, no command could, and the second look of the same figure stood good.
import json, re, subprocess

text = subprocess.run(["git", "grep", "-F", '"look"', "staging", "--", "docs/process/*/measurements/looks.jsonl"], capture_output=True, text=True).stdout
read = {}
for line in text.splitlines():
    _, path, row = line.split(":", 2)
    r = json.loads(row)
    for name, f in r["figures"].items():
        if f.get("by_hand") and f.get("read"):
            read[path, r["task"], r["rule"], name, r["look"]] = f
MISS = ("missed", "damage")
names = lambda f: bool(re.search(r"\.(py|sh)\b|\bmake [a-z]", f["by_hand"]))
fault = [(k, f) for k, f in read.items() if f["stands"] not in MISS]
sound = [(k, f) for k, f in read.items() if f["stands"] in MISS]
first = sum(k[4] == 1 for k, _ in fault)
script = sum(k[4] != 1 and names(f) for k, f in fault)
lost = [k for k, f in sound if k[4] == 1 and not names(f) and read.get((*k[:4], 2), {}).get("stands") == "good"]
print(f"caught {first + script} of {len(fault)} (first look {first}, a script or target named {script}), stopped {len(lost)} of {len(sound)}")
