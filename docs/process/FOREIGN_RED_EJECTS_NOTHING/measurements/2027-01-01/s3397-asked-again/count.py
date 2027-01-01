# Counts, over the lanes of the projects that karo's running build serves, the refused tips left behind by a newer build.
# usage: count.py [start, as 2027-01-01T00:00:00Z]. LEFT: lanes not held whose last batch stands refused by another build than the one
# running for over an hour; TWICE: tips asked again by the build that had refused them; NAMED: percent of refusals that name their build.
import json, os, pathlib, subprocess, sys, time, tomllib

start = sys.argv[1] if len(sys.argv) > 1 else ""
root = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
listed = tomllib.loads(pathlib.Path(root, ".settings/project/projects.toml").read_text())
running = pathlib.Path(os.environ.get("KARO_TOOLS_DIR") or pathlib.Path.home() / ".cache/l7r-tools") / "running"
build = (running / "commit").read_text().strip()
aged = time.time() - running.lstat().st_mtime > 3600
left = twice = refusals = named = held = 0
for name, row in listed["projects"].items():
    log = pathlib.Path(row["path"], ".git/karo-lane/lane.jsonl")
    if name == listed["factory"] or not log.exists():
        continue
    last, seen = None, set()
    for text in log.open():
        x = json.loads(text)
        event = x.get("event")
        if event in ("batch", "reformed") or x.get("state") == "answered":
            last = None
        if event != "unowned" and not (event == "develop-wait" and x.get("state") != "answered"):
            continue
        last = x
        if x["utc"] < start:
            continue
        refusals += 1
        named += bool(x.get("build"))
        key = (x["batch"], x.get("develop"), x.get("build"))
        twice += event == "develop-wait" and x.get("state") != "pending" and bool(x.get("build")) and key in seen
        seen.add(key)
    if last and last.get("build") != build:
        if (log.parent / "hold.json").exists():
            held += 1
        else:
            left += aged
print(f"LEFT {left}, TWICE {twice}, NAMED {round(100 * named / refusals) if refusals else 100}; refusals {refusals}, lanes held by hand {held}")
