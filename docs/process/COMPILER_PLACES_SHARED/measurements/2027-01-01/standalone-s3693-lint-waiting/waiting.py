# Counts, from the Phase lines since a time, the red lints of one crate that stand on another crate red in the same run,
# neither naming a clippy lint (a compile error, or a lint of the compiler's own), and the seconds they took.
# A line of before 2026-12-24 names no run: those of one tree, one make target and less than 10 minutes apart are read as one.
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
        if '"Phase"' not in line or '"lint"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("ev") == "Phase" and row.get("step") == "lint" and row.get("t0", "") >= since:
            runs[row.get("clone"), row.get("run", row.get("make"))].append(row)
above, took = 0, 0.0
at = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00"))
parted = []
for (_, run), rows in runs.items():
    rows.sort(key=lambda r: r["t0"])
    for r in rows:
        if parted and parted[-1][-1] in rows and (isinstance(run, int) or (at(r["t0"]) - at(parted[-1][-1]["t1"])).total_seconds() < 600):
            parted[-1].append(r)
        else:
            parted.append([r])
for rows in parted:
    hard = {r["crates"][0]: r for r in rows if r.get("code") and len(r.get("crates") or []) == 1 and not r.get("lints")}
    for c, r in hard.items():
        if below(c, set()) & set(hard):
            above += 1
            took += (at(r["t1"]) - at(r["t0"])).total_seconds()
print(f"red lints of a crate above a red one: {above}")
print(f"seconds they took: {took:.0f}")
