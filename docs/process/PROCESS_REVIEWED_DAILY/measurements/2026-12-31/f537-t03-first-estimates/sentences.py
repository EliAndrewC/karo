#!/usr/bin/env python3
# Gathers step-sentence's replies into one table of the steps named, a mend of ours in place of the agent's own sentence.
# sentences.py <replies dir> <mends.tsv> <names.txt> <sentences.tsv>
import glob, re, sys

replies, mends, names, out = sys.argv[1:5]
says = {}
for path in sorted(glob.glob(replies + "/*")):
    for line in open(path):
        m = re.match(r"`([^`]+)` \| (.+)", line)
        if m:
            says[m[1]] = m[2].strip()
        elif line.strip():
            print("no row:", line.strip()[:100])
# the build is a step of its own: a test step's sentence claims the run alone
says = {s: t.replace(" is compiled and whether its unit tests pass is known", ": whether its unit tests pass is known, their program having been compiled in a step before this one") if s.startswith("test:") else t for s, t in says.items()}
says.update(l.rstrip("\n").split("\t") for l in open(mends))
steps = [l.strip() for l in open(names)]
print("no sentence:", [s for s in steps if s not in says])
with open(out, "w") as f:
    f.write("".join(f"{s}\t{says[s]}\n" for s in steps if s in says))
