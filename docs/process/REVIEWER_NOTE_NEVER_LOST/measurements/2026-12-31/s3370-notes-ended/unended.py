# Counts the process reviewer notes that have no end yet: no mark, not begun, or partly met or waiting with no task whose file names the note and no question for the GM. Those whose task has closed are counted apart.
import glob, json, subprocess, sys

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
notes = [json.loads(l)["id"] for l in open("docs/process/coverage.jsonl") if l.strip()]
last = {}
for l in open(f"{common}/karo-note-marks/marks.jsonl"):
    try:
        m = json.loads(l)
    except ValueError:
        continue
    if m.get("kind") != "ruling" and m.get("note"):
        last[m["note"]] = m


def holds(on, note):
    """Whether `on` is a question for the GM, or a task, open or closed, whose file names the note."""
    if on.startswith("GM: "):
        return True
    if on in ("", "reviewer"):
        return False
    files = [f for d in ("standalone-tasks", "features/*/tasks", "features/*/tasks/closed") for f in glob.glob(f"specs/*/{d}/{on}.md")]
    return any(note in open(f).read() for f in files)


left, closed = [], []
for n in notes:
    m = last.get(n, {"state": "not-begun"})
    on = m.get("on", "")
    if m["state"] == "not-begun" or (m["state"] in ("partly", "waits") and not holds(on, n)):
        left.append(n)
    elif m["state"] in ("partly", "waits") and not on.startswith("GM: "):
        here = glob.glob(f"specs/open/standalone-tasks/{on}.md") + glob.glob(f"specs/open/features/*/tasks/{on}.md")
        closed += [] if here else [n]
print(f"NOTES {len(notes)}\nUNENDED {len(left)}")
print(" ".join(left))
print(f"CLOSED {len(closed)} (their task has closed: to be marked again) {' '.join(closed)}")
since = sys.argv[1] if len(sys.argv) > 1 else "9"
print(f"MARKED {sum(1 for m in last.values() if m.get('utc', '') > since)}")
