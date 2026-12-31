# Hand-ins whose carry merged a decision's history or ident.json by its rule, each side's entries and figures held against what landed.
#   python3 -I entries.py <repository> <since UTC>
# The event log's `carry` rows (outcome `resolved`) name the kept commit, its parent, the new base and the paths; the landed commit is the
# first on staging after the new base whose subject is `<task>:`.
# LOST may be an entry the builder worded again after the carry: compare its heading at both commits before it is called a miss.
import collections, glob, json, os, re, subprocess, sys

REPO, SINCE = sys.argv[1:3]


def git(*args):
    out = subprocess.run(["git", "-C", REPO, *args], capture_output=True, text=True)
    return out.stdout if out.returncode == 0 else None


def entries(commit, path):
    # history: each `## ` heading with its body, read over the page and the parts it rolls into; ident.json: each item of its lists
    if path.endswith("ident.json"):
        text = git("show", f"{commit}:{path}")
        if text is None:
            return collections.Counter()
        data = json.loads(text)
        return collections.Counter(
            key + " " + json.dumps(item, sort_keys=True) for key, rows in data.items() if isinstance(rows, list) for item in rows)
    folder = path[:path.index("/history")]
    out = collections.Counter()
    for name in (git("ls-tree", "-r", "--name-only", commit, "--", folder + "/history.md", folder + "/history") or "").split():
        for part in re.split(r"(?m)^(?=## )", git("show", f"{commit}:{name}") or "")[1:]:
            out[" ".join(part.split())] += 1
    return out


root = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
rows = {}
for log in glob.glob(root + "/karo-events/*.jsonl"):
    for line in open(log, errors="replace"):
        if '"carry"' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("step") == "carry" and row.get("outcome") == "resolved" and row["t"] >= SINCE and row.get("make") == "builder-done":
            paths = [p for ps in row["conflicts"].values() for p in ps if re.fullmatch(r"docs/process/\w+/(history(/\d+)?\.md|ident\.json)", p)]
            if paths:
                rows[row["commit"]] = (row, paths)
read = gone = unlanded = files = bad = 0
for row, paths in sorted(rows.values(), key=lambda r: r[0]["t"]):
    if any(git("cat-file", "-e", row[k] + "^{commit}") is None for k in ("commit", "parent", "base")):
        gone += 1
        continue
    task = re.escape(row["task"])
    if row["task"].startswith("T"):  # a feature's task: its number from the kept commit's own files
        feature = re.search(r"/features/(\d+)-", git("show", "--name-only", "--format=", row["commit"]) or "")
        task = (feature[1] if feature else r"\d+") + " " + task
    landed = [l.split(" ", 1)[0] for l in (git("log", "--reverse", "--format=%H %s", row["base"] + "..staging") or "").splitlines()
              if re.match(rf"\w+ {task}:", l)]
    if not landed:
        unlanded += 1
        print("NOT LANDED", row["t"], row["task"], *paths)
        continue
    read += 1
    for path in paths:
        files += 1
        was, mine, theirs, now = (entries(c, path) for c in (row["parent"], row["commit"], row["base"], landed[0]))
        for entry in mine.keys() | theirs.keys():
            kept = entry in mine and entry in theirs or entry not in was
            if kept and now[entry] != max(1, theirs[entry], mine[entry]):
                bad += 1
                print("LOST" if not now[entry] else "TWICE", row["t"], row["task"], landed[0][:11], path, entry[:200])
print(f"{read} hand-ins read, {files} files; {gone} whose commits are gone, {unlanded} not landed; {bad} entries lost, reworded or doubled")
