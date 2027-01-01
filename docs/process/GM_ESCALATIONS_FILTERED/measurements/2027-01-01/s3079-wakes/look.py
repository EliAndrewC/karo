# Lays the wakes of a hook in the coordinating session's transcripts since a time beside what `make messages-held` prints of them.
# python3 look.py <since, UTC>, run from a tree of the project
import glob, json, os, re, subprocess, sys

since, seen, wakes = sys.argv[1], set(), []
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo/*.jsonl")):
    for line in open(path, errors="replace"):
        if "<summary>Stop hook feedback</summary>" not in line:
            continue
        rec = json.loads(line)
        # the time is compared without its `Z`, as the tool does; a copy of a transcript holds the same record again
        if rec.get("timestamp", "") < since.rstrip("Z") or rec.get("uuid") in seen:
            continue
        queued = rec.get("attachment") or {}
        if rec.get("type") == "user":
            said = (rec.get("message") or {}).get("content")
        elif queued.get("type") == "queued_command":
            said = queued.get("prompt")
        else:
            continue
        if isinstance(said, list):
            said = "".join(b.get("text") or "" for b in said)
        if not isinstance(said, str) or not said.startswith("<task-notification>"):
            continue
        seen.add(rec.get("uuid"))
        words = said.split('blocking error from command "', 1)[-1].split('": ', 1)[-1]
        wakes.append((rec["timestamp"][:19], words))

told = subprocess.run(["make", "-s", "messages-held", f"SINCE={since}"], capture_output=True, text=True, check=True).stdout
woken = re.findall(r"^(\S+) woken ", told, re.M)
passed = re.findall(r"^NOT COUNTED (\S+): ", told, re.M)
LISTED = ("watchdog:", "watchdog-guard:", "Memory watch (automatic notice", "Issue watch - new activity")
ABOUT = ("your last message", "your final message")
missed = lost = 0
for at, words in wakes:
    counts = not words.startswith(LISTED) or any(a in words for a in ABOUT)
    if at in woken:
        woken.remove(at)
    elif at in passed:
        passed.remove(at)
        lost += counts
    else:
        missed += 1
        print("neither:", at, words[:100])
print(f"wakes neither counted nor printed {missed}")
print(f"wakes to count that were not {lost}")
print(f"wakes read {len(wakes)}")
