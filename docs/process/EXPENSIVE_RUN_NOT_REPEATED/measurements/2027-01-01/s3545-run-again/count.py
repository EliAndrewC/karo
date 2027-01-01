# Counts, over the lanes of the projects that karo's running build serves, the batches stopped on a first pass's refusal and what a newer build made of them.
# usage: count.py [start, as 2027-01-01T00:00:00Z]. LEFT: lanes not held whose open batch stands stopped on a refusal by another build than the one
# running for over an hour; TWICE: red runs of a set and content that the same build had refused; NAMED: percent of refusals that name their build.
import json, os, pathlib, subprocess, sys, time, tomllib

start = sys.argv[1] if len(sys.argv) > 1 else ""
root = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
listed = tomllib.loads(pathlib.Path(root, ".settings/project/projects.toml").read_text())
running = pathlib.Path(os.environ.get("KARO_TOOLS_DIR") or pathlib.Path.home() / ".cache/l7r-tools") / "running"
build = (running / "commit").read_text().strip()
aged = time.time() - running.lstat().st_mtime > 3600
left = twice = refusals = named = held = lanes = 0
for name, row in listed["projects"].items():
    log = pathlib.Path(row["path"], ".git/karo-lane/lane.jsonl")
    if name == listed["factory"] or not log.exists():
        continue
    lanes += 1
    stopped, red, barred = None, set(), {}
    for text in log.open():
        x = json.loads(text)
        event, batch = x.get("event"), x.get("batch")
        if event == "batch":
            stopped, red, barred = None, set(), {}
        elif event == "run" and x.get("content"):
            key = (tuple(x["set"]), x["content"])
            last = list(barred)[-1] if barred else None
            twice += x["utc"] >= start and last is not None and key in barred[last]
            red.add(key)
            stopped = None
        elif event == "owed" and "refused" in x and "answer" not in x:
            stopped = x
            barred.pop(x.get("build"), None)
            barred[x.get("build")] = set(red)
            if x["utc"] >= start:
                refusals += 1
                named += bool(x.get("build"))
        elif batch and event not in ("owed", "attribute"):
            stopped = None
    if stopped and stopped.get("build") != build:
        if (log.parent / "hold.json").exists():
            held += 1
        else:
            left += aged
print(f"LEFT {left}, TWICE {twice}, NAMED {round(100 * named / refusals) if refusals else 100}; refusals {refusals}, lanes {lanes}, held by hand {held}")
