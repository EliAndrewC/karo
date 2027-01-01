# Counts since <UTC time>, in the memory sampler's rows with more compilers than the setting `compiler-places` has now: the project's own
# builds named outside the places with no jobserver and two or more compilers (a build told it has nothing to compile has one, and is
# rightly named), and the rows two or more past the count (one past is the ninth place) that name no build at all.
import glob, json, os, sys

since = sys.argv[1]
until = sys.argv[2] if len(sys.argv) > 2 else "9"
events = os.environ.get("KARO_EVENTS", "/karo/.git/karo-events")
try:
    places = int(open(os.path.expanduser("~/.cache/karo-build-slots/compiler-places")).read())
except (OSError, ValueError):
    places = 8
builds, past, unnamed, most = {}, 0, 0, 0
for name in glob.glob(f"{events}/samples/mem-samples*.jsonl"):
    for line in open(name, errors="ignore"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if not since <= row.get("utc", "") < until:
            continue
        named = row.get("off_pool") or []
        if row.get("rustc", 0) > places:
            past += 1
            unnamed += row["rustc"] > places + 1 and not named
        ours = [e for e in named if "/.cache/l7r-cargo-target/" in str(e.get("target")) and e.get("jobserver") == "none"]
        for e in ours:
            builds[e["pid"]] = max(e["rustc"], builds.get(e["pid"], 0))
        if ours:
            most = max(most, row["rustc"] - sum(e["rustc"] for e in named if e not in ours))
print(f"project builds wrongly named: {sum(n > 1 for n in builds.values())}")
print(f"project builds named with one compiler: {sum(n == 1 for n in builds.values())}")
print(f"rows two past the count that name no build: {unnamed}")
print(f"rows past the count: {past}")
print(f"most compilers in a row that named one, the others outside taken off: {most}")
