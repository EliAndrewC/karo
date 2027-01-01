# Counts, from the Phase lines since a time, the red test builds of one crate that stands on another crate red in the same run.
# Words: the time, as 2027-01-02T00:00 (UTC).
import collections, datetime, glob, json, os, re, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
root = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip()


def below(crate, seen):
    # the crates `crate` (a directory) names by path, dev-dependencies too, and the ones those name without theirs
    def named(at, dev):
        try:
            text = open(os.path.join(root, at, "Cargo.toml")).read()
        except OSError:
            return []
        if not dev:
            text = text.split("[dev-dependencies]")[0]
        return [os.path.normpath(os.path.join(at, p)) for p in re.findall(r'path = "([^"]+)"', text) if not p.endswith(".rs")]

    todo = named(crate, True)
    while todo:
        at = todo.pop()
        if at != crate and at not in seen:
            seen.add(at)
            todo.extend(named(at, False))
    return seen


runs = collections.defaultdict(list)
for path in glob.glob(git + "/karo-events/*.jsonl"):
    day = datetime.datetime.fromtimestamp(os.path.getmtime(path), datetime.timezone.utc)
    if day.strftime("%Y-%m-%dT%H:%M") < since:
        continue
    for line in open(path, errors="replace"):
        if '"Phase"' not in line or '"build"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("ev") == "Phase" and row.get("step") == "build" and row.get("t0", "") >= since and "run" in row:
            runs[row["clone"], row["run"]].append(row)
above = 0
for rows in runs.values():
    alone = {r["crates"][0] for r in rows if r.get("code") and len(r.get("crates") or []) == 1}
    above += sum(1 for c in alone if below(c, set()) & alone)
print(f"red builds of a crate above a red one: {above}")
