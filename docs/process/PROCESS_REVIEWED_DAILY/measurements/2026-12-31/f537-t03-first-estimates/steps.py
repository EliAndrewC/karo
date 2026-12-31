#!/usr/bin/env python3
# Lists every step that our logs hold over some days, by total time, and says which of them the first estimates must cover.
# steps.py <git common dir> <guard log dir> <end, UTC, YYYY-MM-DDTHH:MM> <days> <out dir> <repo> <since, UTC>
# A step is named only where it still stands: its command is a make target of <repo> or a source of the log, its crate is there, and it has
# run since <since> (the map project's side left this repository on 2026-12-29).
# Writes <out dir>/steps.tsv (the times: never shown to an agent) and <out dir>/names.txt (the names alone, in alphabetical order).
import collections, datetime, glob, json, os, re, statistics, sys

common, guards, end, days, out, repo, since = sys.argv[1:8]
at = lambda s: datetime.datetime.fromisoformat(s.rstrip("Z"))
hi = at(end)
lo = hi - datetime.timedelta(days=float(days))
took = collections.defaultdict(list)   # a step's seconds, a run each
crates = collections.defaultdict(list)  # test:<crate>: the same seconds as <make>:test, told apart, so in no total
left = collections.Counter()
last = {}                               # when a step last ran

inside = lambda s: lo <= at(s) < hi

for path in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"Phase"' not in line and '"PostToolUse' not in line:
            continue
        try:
            v = json.loads(line)
        except ValueError:
            left["a line that will not read"] += 1
            continue
        stamp = v.get("t1") or v.get("t") or ""
        if not stamp or not inside(stamp):
            continue
        make = v.get("make") or ""
        if v["ev"] == "Phase":
            step, src = v.get("step") or "", v.get("src") or ""
            if src == "overlap" or step == "shared-build":  # no steps: call_time.rs, `no_step`
                left["a record that is no step (overlap, shared-build)"] += 1
                continue
            if not (v.get("t0") and v.get("t1") and step):
                left["a phase with no beginning or name"] += 1
                continue
            s = (at(v["t1"]) - at(v["t0"])).total_seconds() - (v.get("asleep") or 0)
            name = f"{make or src}:{step}"
            took[name].append(s)
            last[name] = max(last.get(name, ""), stamp)
            if step == "test" and v.get("crates"):
                for c in v["crates"]:
                    crates["test:" + c].append(s / len(v["crates"]))
                    last["test:" + c] = max(last.get("test:" + c, ""), stamp)
        elif v["ev"] in ("PostToolUse", "PostToolUseFailure") and make:
            took["make:" + make].append((v.get("ms") or 0) / 1000)
            last["make:" + make] = max(last.get("make:" + make, ""), stamp)

for path in (guards + "/stop-timing.1.tsv", guards + "/stop-timing.tsv"):
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if len(f) < 4 or "/" in f[2] or not inside(f[0]):  # a guard's own part lies inside the guard's row
            continue
        name = "hook:" + (f[1] if f[2] == "(all)" else f[2])
        took[name].append(float(f[3]))
        last[name] = max(last.get(name, ""), f[0])

for line in open(common + "/karo-lane/lane.jsonl"):
    if '"event":"run"' not in line:
        continue
    v = json.loads(line)
    if inside(v["utc"]):
        for c in v.get("checks") or []:
            name = "promotion:" + c["target"].split(" ")[0]
            took[name].append((c.get("minutes") or 0) * 60)
            last[name] = max(last.get(name, ""), v["utc"])

targets = {"rust", "gate", "hooks", "check", "hand-in"}  # and the log's own sources, of steps run outside any target
for path in [repo + "/Makefile", *glob.glob(repo + "/scripts/make/*.mk")]:
    for line in open(path):
        m = re.match(r"([a-z0-9][\w. -]*?)\s*:(?!=)", line)
        targets |= set(m[1].split()) if m else set()


def stands(name):
    kind, rest = name.split(":", 1)
    here = {"test": os.path.isdir(f"{repo}/{rest}"), "make": rest in targets, "hook": True, "promotion": True}
    return here.get(kind, kind in targets) and last[name] >= since


OFTEN = 100 * float(days)  # GUESS: a step that runs 100 times a day or more is estimated however short it is
LONG = 0.97                # GUESS: of the whole time, so that the 90 in 100 of SC-001 still hold a week on


def pick(rows, often):
    rows = sorted(rows.items(), key=lambda r: -sum(r[1]))
    rows = [r for r in rows if stands(r[0])]
    whole, had, names = sum(sum(r) for _, r in rows), 0, set()
    for name, runs in rows:
        if had < LONG * whole or len(runs) >= often:
            names.add(name)
        had += sum(runs)
    return names


named = pick(took, OFTEN) | pick(crates, float("inf"))
os.makedirs(out, exist_ok=True)
with open(out + "/steps.tsv", "w") as f:
    f.write("step\truns\ttotal_s\tmedian_s\tlongest_s\testimated\n")
    for name, runs in sorted({**took, **crates}.items(), key=lambda r: -sum(r[1])):
        f.write(f"{name}\t{len(runs)}\t{sum(runs):.0f}\t{statistics.median(runs):.2f}\t{max(runs):.1f}\t{'yes' if name in named else 'no'}\n")
with open(out + "/names.txt", "w") as f:
    f.write("".join(n + "\n" for n in sorted(named)))
whole = sum(map(sum, took.values()))
held = sum(sum(r) for n, r in took.items() if n in named)
print(f"{len(took)} steps and {len(crates)} crates' tests, {whole / 3600:.0f} hours; {len(named)} named, holding {100 * held / whole:.1f} in 100 of the time")
gone = sum(sum(r) for n, r in took.items() if not stands(n))
print(f"steps that no longer stand: {sum(not stands(n) for n in took)}, {100 * gone / whole:.1f} in 100 of the time, none named")
print("left out:", dict(left))
