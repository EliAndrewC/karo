# The commits on `staging` since a time that change a guard's source, the root Makefile or a piece of it, sorted by who made them,
# and those with no `GUARD_EDIT_OK:` line counted. Writes nothing.
# PROCESS: GUARD_EDIT_STATES_REASON.builders_source_at_hand_in
#   python3 -I reasons.py <since, ISO UTC>
# HAND-INS: a commit that `make builder-done` made, told by its trailer. The rule holds these alone.
# REVERTS: the lane's own `eject: revert ...`, which takes a named commit back and is asked no reason.
# OTHERS: every other commit, such as one a session made by hand.
import re
import subprocess
import sys

HELD = re.compile(r"^(rust/guard/(?:[a-z_]+/){0,2}(?:src/.+|Cargo\.toml)|Makefile|scripts/make/[^/]+\.mk)$")
TEST = re.compile(r"(/tests\.rs|/tests/[^ ]*)$")
REASON = re.compile(r"GUARD_EDIT_OK: *\S")


def main(since):
    out = subprocess.run(
        ["git", "log", "staging", "--full-history", "--no-merges", "--no-renames", f"--since={since}", "--name-only",
         "--format=%x01%h%x02%B%x02", "--", "rust/guard", "Makefile", "scripts/make"],
        check=True, capture_output=True, text=True).stdout
    kinds = {"HAND-INS": [], "REVERTS": [], "OTHERS": []}
    for one in out.split("\x01")[1:]:
        sha, said, files = one.split("\x02")
        if not any(HELD.match(f) and not TEST.search(f) for f in files.split("\n")):
            continue
        kind = ("REVERTS" if said.startswith("eject: revert ")
                else "HAND-INS" if "\nLedger-rows: written by the hand-in" in said else "OTHERS")
        kinds[kind].append((sha, said.split("\n")[0][:90], bool(REASON.search(said))))
    for kind, rows in kinds.items():
        bare = [r for r in rows if not r[2]]
        print(f"{kind} {len(rows)}, WITH NO REASON {len(bare)}")
        for sha, subject, _ in bare:
            print(f"  {sha} {subject}")


main(sys.argv[1])
