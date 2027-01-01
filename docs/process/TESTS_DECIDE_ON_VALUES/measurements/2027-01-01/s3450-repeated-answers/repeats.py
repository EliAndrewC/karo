# repeats.py <trace> [<test words>]: the git starts a trace (trace.py) holds, and how many gave the answer that the same words gave last in
# that test: of each kind, what the answer depends on, its starts and its repeats. The steps that change a repository are told apart.
# A line of the trace: kind (S start, A answer), time, test, directory, words, input, environment, the answer's hash, its length, callers.
import collections, sys

ACTS = """add commit update-ref checkout reset clean update-index read-tree worktree revert merge cherry-pick fetch push mv rm
checkout-index symbolic-ref commit-tree merge-tree merge-file hash-object config init mktree branch""".split()
TREE = ["status", "grep", "check-attr"]


def words(row):
    said, where = row[4].split("\x1f"), row[3]
    while said and said[0] in ("-C", "-c", "--git-dir", "--literal-pathspecs"):
        if said[0] == "--literal-pathspecs":
            said = said[1:]
            continue
        where += "|" + said[1]
        said = said[2:]
    return where, said


def kind(said):
    sub = said[0] if said else "?"
    if sub in ACTS:
        return "a step that changes the repository"
    if sub == "write-tree" or "--cached" in said or sub == "ls-files" and "--others" not in said:
        return "what the index holds"
    if sub in TREE or sub == "ls-files" or sub == "diff" and "HEAD" in said:
        return "what the work tree holds"
    if sub == "for-each-ref" or "--all" in said or "-g" in said:
        return "every ref under a name"
    return "what commits hold"


rows = [line.rstrip("\n").split("\t") for line in open(sys.argv[1], errors="replace")]
only = sys.argv[2] if len(sys.argv) > 2 else ""
starts, again, last = collections.Counter(), collections.Counter(), {}
for row in rows:
    if row[0] == "S" and only in row[2]:
        starts[kind(words(row)[1])] += 1
for row in sorted((r for r in rows if r[0] == "A" and only in r[2]), key=lambda r: int(r[1])):
    where, said = words(row)
    asked = (row[2], where, tuple(said), row[5], row[6])
    again[kind(said)] += last.get(asked) == row[7]
    last[asked] = row[7]
for name, n in starts.most_common():
    print(f"{n:6} starts {again[name]:5} repeats  {name}")
print("STARTS", sum(starts.values()))
print("REPEATS", sum(again[k] for k in again if k not in ("a step that changes the repository",)))
