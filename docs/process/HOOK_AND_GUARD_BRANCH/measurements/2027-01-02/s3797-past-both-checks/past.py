# The rule: `guard_from_develop`. Counts since <UTC time> the cargos seen building a program of the tools, or anything by their profile,
# outside the places the sampler knows, into a target that is none of the project's own: what a script gets past both checks of a cargo's
# words. An optimized one counts whoever holds a place for it. An unoptimized one under a place's jobserver is what a launcher may build in
# a copy (S3793), and is printed apart.
import glob, json, os, re, sys

since = sys.argv[1]
events = os.environ.get("KARO_EVENTS", "/karo/.git/karo-events")
seen, launched = {}, set()
for name in glob.glob(f"{events}/samples/mem-samples*.jsonl"):
    for line in open(name, errors="ignore"):
        if '"off_pool"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row["utc"] < since:
            continue
        for e in row["off_pool"]:
            args, target = str(e.get("args")), str(e.get("target"))
            if e.get("comm") != "cargo" or "/.cache/l7r-" in target or "/ext/builds/l7r-" in target:
                continue
            optimized = re.search(r"--release| -r |--profile[ =]tool", args)
            tools = re.search(r"-p ?(karo|l7r)[_-]|/rust/Cargo.toml", args)
            if "--profile tool" in args or (tools and (optimized or re.search(r" (build|run|install|b|r) ", args))):
                if "build-slots/jobserver-" in str(e.get("jobserver")) and not optimized:
                    launched.add((e.get("pid"), args))
                else:
                    seen[e.get("pid"), args] = target
print(f"tool builds past both checks: {len(seen)}")
print(f"unoptimized builds under a place, in a copy: {len(launched)}")
for (pid, args), target in sorted(seen.items(), key=str)[:40]:
    print(" ", pid, args[-120:], target)
