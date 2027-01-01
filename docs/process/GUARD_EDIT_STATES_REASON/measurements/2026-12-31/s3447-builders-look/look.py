# PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after
# Finds, since a time, how long guard-file-hooks took after a builder's call, whether a hand-in changed a guard file with no reason, and
# which trees the files of the look's refusals stood in. Writes nothing.
#   python3 -I look.py <since, ISO UTC>
# BUILDERS' AFTER-RUNS: the rows of ~/.claude/guard-log/stop-timing*.tsv, which hold a run only where the hooks of its call took a second
# together, so the mean is that of slow calls.
# HAND-INS: commits on `staging` that `make builder-done` made and that change a file of HELD, the list of `guard_files.rs` (`named`).
# REFUSALS: the guard log's `script-write` rows, by the trees of the files each names.
import glob
import json
import os
import re
import subprocess
import sys
import tarfile

HOME = os.path.expanduser("~/.claude/guard-log/")
BUILDERS = re.compile(r"/\.worktrees/(?:b|light)\d+(?:/|$)")
HELD = re.compile(
    r"^(rust/guard/(?:[a-z_]+/){0,2}(?:src/.+|Cargo\.toml)|Makefile|scripts/make/[^/]+\.mk|scripts/(?:.*/)?[^/]*-hooks\.sh"
    r"|scripts/hooks/(?:karo-guard\.sh|karo-kept\.sh|karo-hook)|\.claude/settings\.json|tests/rolls\.py"
    r"|\.settings/switches\.toml|\.settings/project/guards\.toml)$")
TEST = re.compile(r"(/tests\.rs|/tests/[^ ]*)$")
REASON = re.compile(r"GUARD_EDIT_OK: *\S")


def log_rows(since):
    for day in sorted(glob.glob(HOME + "archive/*.tar.gz")):
        if os.path.basename(day)[:10] >= since[:10]:
            with tarfile.open(day) as t:
                for m in t:
                    if m.isfile() and m.name.endswith(".json"):
                        yield t.extractfile(m).read()
    for f in glob.glob(HOME + "20*.json"):
        with open(f, "rb") as h:
            yield h.read()


def main(since):
    took = []
    for f in glob.glob(HOME + "stop-timing*.tsv"):
        for line in open(f, errors="replace"):
            p = line.rstrip("\n").split("\t")
            if len(p) > 5 and p[0] >= since and p[1].startswith("PostToolUse") and p[2] == "guard-file-hooks" and BUILDERS.search(p[5]):
                took.append(float(p[3]))
    mean = sum(took) / len(took) if took else 0
    print(f"BUILDERS' AFTER-RUNS {len(took)}, MEAN SECONDS {mean:.2f}, MINUTES {sum(took) / 60:.1f}")
    out = subprocess.run(
        ["git", "log", "staging", "--full-history", "--no-merges", "--no-renames", f"--since={since}", "--name-only",
         "--format=%x01%h%x02%B%x02"], check=True, capture_output=True, text=True).stdout
    made, bare = 0, []
    for one in out.split("\x01")[1:]:
        sha, said, files = one.split("\x02")
        if "\nLedger-rows: written by the hand-in" in said and any(HELD.match(f) and not TEST.search(f) for f in files.split("\n")):
            made += 1
            if not REASON.search(said):
                bare.append(f"{sha} {said.splitlines()[0][:90]}")
    print(f"HAND-INS {made}, WITH NO REASON {len(bare)}")
    for b in bare:
        print("  " + b)
    sorts = {"builders' trees alone": 0, "another tree": 0}
    for raw in log_rows(since):
        try:
            j = json.loads(raw)
        except ValueError:
            continue
        if isinstance(j, dict) and j.get("utc", "") >= since and j.get("guard") == "guard-file" and j.get("rule") == "script-write":
            files = j.get("detail", "").split()
            sorts["builders' trees alone" if files and all(BUILDERS.search(f) for f in files) else "another tree"] += 1
    print("REFUSALS " + ", ".join(f"{k}: {n}" for k, n in sorts.items()))


main(sys.argv[1])
