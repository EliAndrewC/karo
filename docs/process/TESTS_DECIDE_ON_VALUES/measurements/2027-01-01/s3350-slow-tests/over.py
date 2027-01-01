# lists the tests over 0.1 s outside e2e modules that S3350 found and did not take, from the saved output of make test-times
import glob, re, sys
out = {}
for f in sorted(glob.glob(sys.argv[1]), key=lambda f: "final" in f):
    s = open(f).read()
    m = re.search(r"test-times: (rust/\S+): \d+ over", s)
    if not m: continue
    out[m[1]] = [(t, v) for v, t in re.findall(r"OVER (\d\.\d+) s  (\S+) \(load [\d.]+\)(?!  \(declared)", s) if "::e2e::" not in t]
print("crate\ttest\ts")
for c, r in sorted(out.items()):
    for t, v in r: print(c, t, v, sep="\t")
