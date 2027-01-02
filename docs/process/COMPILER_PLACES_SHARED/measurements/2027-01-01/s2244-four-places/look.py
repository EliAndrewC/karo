# Counts, from the sampler's samples since a time, how the machine fared while the memory limit was lowered: the samples taken a minute or
# more after a lowering, and the share of them with over 5 compilers; and the steps down of the builder count, by what they name.
# Words: the time, as 2027-01-01T00:00 (UTC).
import datetime, glob, json, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
stamp = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
rows = []
for path in glob.glob(git + "/karo-events/samples/mem-samples*.jsonl"):
    for line in open(path, errors="replace"):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("utc", "") >= since:
            shared = (r.get("shared") or {}).get("max")
            limits = [x for x in (r.get("max"), shared) if isinstance(x, int)]
            if limits and isinstance(r.get("rustc"), int):
                rows.append((stamp(r["utc"]), min(limits), r["rustc"]))
rows.sort()
began, low, over, most = None, 0, 0, 0
for at, limit, n in rows:
    if limit > 8.5 * 2**30:
        began = None
        continue
    began = at if began is None else began
    if at - began >= 60:
        low, over, most = low + 1, over + (n > 5), max(most, n)
steps = other = 0
for path in glob.glob(git + "/karo-events/samples/sampler*.log"):
    for line in open(path, errors="replace"):
        w = line.split()
        if line[:4].isdigit() and line[:16] >= since[:16] and len(w) > 4 and w[1] == "builders" and w[4].rstrip(":").isdigit() and int(w[4]) < int(w[2]):
            steps, other = steps + 1, other + ("process slots" not in line)
print(f"samples a minute into a lowered limit: {low}")
print(f"with over 5 compilers, percent: {100 * over / max(low, 1):.1f}")
print(f"most compilers: {most}")
print(f"steps down of the builder count: {steps}")
print(f"steps down for another reason than the process slots: {other}")
