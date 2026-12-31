# S3312: promotion's snapshots taken at or after argv[1] in one project's lane log (argv[2], its git directory): how many lacked code that
# the `develop` they were taken over held, how many of those ran red, how many were held as lacking it with no check run, and how many
# red ones were asked again with the code `develop` took during the run. Figures of the `looks` trigger of S3312. A third word `each`
# prints a row for each snapshot that lacked code.
import json, subprocess, sys

since, common = sys.argv[1], sys.argv[2]


def git(*words):
    said = subprocess.run(["git", f"--git-dir={common}", *words], capture_output=True, text=True)
    return said.returncode, said.stdout


def code(path):
    # as `not_spec` of `rust/gate/crates/land_filing/src/fast_track.rs` parts a filing's files from code, the main of them
    filed = path.startswith(("specs/", "docs/records/", "docs/process/audits/", ".claude/agents/", ".tooling/logs/"))
    return not (filed or path.endswith(("/refs.json", ".jsonl")))


taken, red, held, asked = {}, {}, 0, 0
for line in open(f"{common}/karo-lane/lane.jsonl"):
    x = json.loads(line)
    if x.get("tier") != "check" or x["utc"] < since:
        continue
    if x["event"] == "snapshot":
        taken[x["snapshot"]] = x
    elif x["event"] == "run" and not x.get("repair"):
        red[x["snapshot"]] = x["code"] != 0
        held += "lacks-develop" in x["red"]
    asked += x["event"] == "asked-mended"
lacking = []
for sha, x in taken.items():
    if git("merge-base", "--is-ancestor", x["develop"], sha)[0] == 0:
        continue
    # what merging `develop` in would change, its conflicts in it; read from a merge base, what the two took from each other would count
    merged = git("merge-tree", "--write-tree", sha, x["develop"])[1].split("\n")[0]
    if any(code(p) for p in git("diff", "--no-renames", "--name-only", sha, merged)[1].splitlines()):
        lacking.append(sha)
        if "each" in sys.argv:
            print(x["utc"], x["id"], "prefix" if x.get("first") else "whole", "red" if red.get(sha) else "green")
print(f"snapshots: {len(taken)}; lacking code develop held: {len(lacking)}; red so: {sum(red.get(s, False) for s in lacking)}; "
      f"held for it with no check run: {held}; reds asked again with develop's later code: {asked}")
