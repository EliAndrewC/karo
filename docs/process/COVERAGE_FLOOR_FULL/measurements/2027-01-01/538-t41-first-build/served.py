# Counts, since ARGS={start} and before an end where one is given, the libraries that coverage builds in builders' trees had no build of, and
# how many of them the shared cache served.
import datetime, json, pathlib, re, subprocess, sys

when = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
at = lambda n, other: (float(sys.argv[n]) if sys.argv[n].replace(".", "").isdigit() else when(sys.argv[n])) if len(sys.argv) > n else other
since, until = at(1, 0.0), at(2, float("inf"))
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
builds = asked = served = 0
for path in sorted(pathlib.Path(common, "karo-events").glob("*.jsonl")):
    if path.stat().st_mtime < since:
        continue
    for line in path.open(errors="replace"):
        if '"step":"cover-build"' not in line or '"units"' not in line:
            continue
        row = json.loads(line)
        if row["code"] or not since <= when(row["t0"]) < until or not re.search(r"/b\d+$", row.get("clone", "")):
            continue
        new = [u for u in row["units"] if u.get("kind", "").startswith("lib") and (u.get("why") or "").startswith("none")]
        builds += bool(new)
        asked += len(new)
        served += sum(bool(u.get("served")) for u in new)
print(f"coverage builds that met a library with no build: {builds}")
print(f"libraries served: {100 * served // asked if asked else 100} of 100 ({served} of {asked})")
