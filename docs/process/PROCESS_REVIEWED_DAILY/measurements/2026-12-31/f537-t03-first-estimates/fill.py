#!/usr/bin/env python3
# Reads step-estimate's answers, writes .settings/step-estimates.json from them, and says how much of the time has an estimate.
# fill.py <repo> <names.txt> <sentences.tsv> <answers dir> <steps.tsv> <date>
import glob, json, re, sys

repo, names, sentences, answers, times, on = sys.argv[1:7]
SIZES = ["under 0.1 s", "some tenths", "about 1 s", "some seconds", "tens of seconds", "minutes"]
steps = [l.strip() for l in open(names)]
says = dict(l.rstrip("\n").split("\t", 1) for l in open(sentences))
rows, faults = {}, []
for path in sorted(glob.glob(answers + "/*.json")):
    for line in json.load(open(path))["result"].splitlines():
        m = re.match(r"\s*`?([^`|]+?)`?\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|\s*(.+?)\s*$", line)
        if not m or m[1] not in says:
            faults.append(f"{path}: no row: {line[:120]}") if line.strip() else None
            continue
        size = m[2].strip("`")
        if size not in SIZES:
            faults.append(f"{m[1]}: {size}: {m[4]}")
        rows[m[1]] = dict(step=m[1], accomplishes=says[m[1]], size=size, per=m[3].strip("`"), reason=m[4], on=on, raised=[])
faults += [f"{s}: no estimate" for s in steps if s not in rows]
if faults:
    sys.exit("\n".join(faults))
with open(repo + "/.settings/step-estimates.json", "w") as f:
    f.write("[\n" + ",\n".join("  " + json.dumps(rows[s], ensure_ascii=False) for s in sorted(steps)) + "\n]\n")
whole = held = 0
for line in list(open(times))[1:]:
    step, _, total = line.split("\t")[:3]
    if not step.startswith("test:"):  # the same seconds as the `<command>:test` steps
        whole += int(total)
        held += int(total) * (step in rows)
print(f"{len(rows)} estimates, over {100 * held / whole:.1f} in 100 of the steps' time")
print({s: sum(r["size"] == s for r in rows.values()) for s in SIZES})
