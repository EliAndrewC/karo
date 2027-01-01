# Counts, from the lane's lint-fix logs and every transcript since a time, the crates whose lint fix failed by another crate's library
# that does not compile, those a fix told as waiting on one instead, and those told waiting with no error of a compiler beside them.
# Words: the time, as 2027-01-02T00:00 (UTC), and `list` for each case by name.
import datetime, glob, json, os, re, subprocess, sys

since = sys.argv[1]
git = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
FAILED = "rust-checks: lint --fix FAILED on "
when = lambda p: datetime.datetime.fromtimestamp(os.path.getmtime(p), datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M")


def texts(v):
    if isinstance(v, str):
        yield v
    elif isinstance(v, list):
        for x in v:
            yield from texts(x)
    elif isinstance(v, dict):
        for k in ("text", "content"):
            yield from texts(v.get(k))


calls = {"lane": [], "session": []}
for path in glob.glob(git + "/karo-lane/attempts/*.lint-fix"):
    if when(path) >= since:
        calls["lane"].append((path, open(path, errors="replace").read()))
# grep first: read line by line here, a month of transcripts takes over three minutes
found = subprocess.run(["grep", "-rlF", "--include=*.jsonl", FAILED, os.path.expanduser("~/.claude/projects")], capture_output=True, text=True)
for path in found.stdout.splitlines():
    if when(path) < since:
        continue
    for line in open(path, errors="replace"):
        if FAILED not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("timestamp", "") < since or not isinstance(row.get("message"), dict):
            continue
        for part in row["message"].get("content") or []:
            if isinstance(part, dict) and part.get("type") == "tool_result":
                calls["session"].append((path, "\n".join(texts(part))))
again, waits, bare = {"lane": 0, "session": 0}, 0, 0
for kind, outs in calls.items():
    for path, text in outs:
        for block in re.split("(?m)^(?=" + FAILED + ")", text)[1:]:
            crate = re.match(r"(\S+)", block[len(FAILED):])
            if not crate:
                continue
            crate = crate[1]
            block = re.split(r"(?m)^(?:== |make: |rust-checks: |karo-gate: )(?!no crate built on)", block[len(FAILED):])[0]
            # a package was called l7r_<name> until 2026-12-29 and is karo_<name> since
            bare_name = lambda n: re.sub("^(l7r|karo)_", "", n)
            names = set(map(bare_name, re.findall(r"(?m)^error: could not compile `([^`]+)` \(lib\)", block)))
            own = re.search(r'(?m)^name = "([^"]+)"', open(crate + "/Cargo.toml").read()) if os.path.exists(crate + "/Cargo.toml") else None
            if "not built: it waits on " in block:
                waits += 1
                bare += "error" not in text.replace(block, "")
            elif own and names - {bare_name(own[1])}:
                again[kind] += 1
                if "list" in sys.argv:
                    print(kind, crate, sorted(names), os.path.basename(path))
print(f"lint fixes red by another crate's library: {sum(again.values())} ({again['lane']} in the lane's logs)")
print(f"crates told waiting: {waits}")
print(f"told waiting with no error beside: {bare}")
