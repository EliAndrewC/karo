# Counts since <UTC time> the scratch builds seen compiling outside the compiler places (a target that is none of the project's own), the
# samples that saw one or saw compilers under no cargo, and the builds that the cargo first on a session's PATH ran.
import glob, json, os, sys

since = sys.argv[1]
events = os.environ.get("KARO_EVENTS", "/karo/.git/karo-events")
builds, orphans, samples, targets = set(), 0, 0, {}
for name in glob.glob(f"{events}/samples/mem-samples*.jsonl"):
    for line in open(name, errors="ignore"):
        if '"off_pool"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        # the project's own builds there are those told they have nothing to compile, one compiler each
        out = [e for e in row["off_pool"] if "/.cache/l7r-" not in str(e.get("target")) and "/ext/builds/l7r-" not in str(e.get("target"))]
        if row["utc"] < since or not out:
            continue
        samples += 1
        builds |= {(e.get("pid"), e.get("args")) for e in out if e.get("comm") == "cargo"}
        for e in out:
            targets.setdefault(e.get("pid"), set()).add(e.get("target"))
        orphans += any(e.get("comm") != "cargo" for e in out)
ran = failed = 0
for name in glob.glob(f"{events}/*.jsonl"):
    for line in open(name, errors="ignore"):
        if '"placed-cargo"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("name") == "placed-cargo" and row.get("step") == "build" and str(row.get("t") or "") >= since:
            ran += 1
            # cargo's own red is 101; these are the shell's, where no cargo ran
            failed += row.get("code") in (1, 126, 127)
print(f"scratch builds seen outside the places: {len(builds)}")
print(f"samples that saw one: {samples}")
print(f"samples with compilers under no cargo: {orphans}")
print(f"placed builds that could not start: {failed}")
print(f"builds by the placed cargo: {ran}")
for pid, args in sorted(builds, key=str)[:40]:
    print(" ", pid, str(args)[-90:], next(iter(targets[pid])))
