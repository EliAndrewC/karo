"""Counts the builders' own calls of `make rust-recheck` since a time, from the transcripts, and what became of those cut by a time limit.

    python3 -I cuts.py <from UTC>

The keeper (scripts/gates/last-run.sh) logs a `run-start` of each run it ends, in the event log, with the session's id. A cut call is
kept where such a run began during it, or during an earlier cut call of the same words, which it then followed. One whose run was ended
early, its code edited, is counted as lost too: read those by hand.
"""
import glob, json, os, re, subprocess, sys
from datetime import datetime

lo = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
ROOT = os.path.expanduser("~/.claude/projects/")
ASKED = re.compile(r"(?:^|[;&|(]\s*|\btimeout (?:-\S+ )*\d+\w? |\s)make\b[^|;&\n]*\brust-recheck\b[^|;&\n]*")
CUT = re.compile(r"Exit code (?:124|143)\b|^(?:124|143)$|last-run: this call was stopped", re.M)
NAMES = {"cover": "coverage"}  # a step whose answer has another name


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
runs = {}
for path in glob.glob(common + "/karo-events/*.jsonl"):
    if os.path.getmtime(path) >= lo:
        for line in open(path, errors="replace"):
            if '"run-start"' in line and '"rust-recheck"' in line:
                row = json.loads(line)
                runs.setdefault(row.get("sid"), []).append(at(row["t0"]))
calls = cut = lost = other = 0
seen = set()
for path in sorted(glob.glob(ROOT + "-karo--worktrees-*/**/*.jsonl", recursive=True)):
    try:
        if os.path.getmtime(path) < lo:
            continue
        lines = open(path, errors="replace").read().splitlines()
    except FileNotFoundError:  # swept while this ran
        continue
    asked, kept = {}, set()
    for line in lines:
        if "rust-recheck" not in line and not any(i in line for i in asked):
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        parts = (row.get("message") or {}).get("content")
        for part in parts if isinstance(parts, list) else []:
            if not isinstance(part, dict):
                continue
            if part.get("type") == "tool_use" and part.get("name") == "Bash" and "timestamp" in row:
                command = part["input"].get("command", "")
                began = at(row["timestamp"])
                found = ASKED.search(command)
                if found and began >= lo and not re.search(r"grep|pgrep", command[: found.start()].split("\n")[-1].split(";")[-1]):
                    asked[part["id"]] = (found.group(0), began)
            elif part.get("type") == "tool_result" and part.get("tool_use_id") in asked and part["tool_use_id"] not in seen:
                seen.add(part["tool_use_id"])
                words, began = asked.pop(part["tool_use_id"])
                text = part.get("content")
                if isinstance(text, list):
                    text = "\n".join(p.get("text", "") for p in text if isinstance(p, dict))
                text = text or ""
                calls += 1
                step = re.search(r"\bSTEP=(\w+)", words)
                told = re.search(r"^answer: (\w+) done", text, re.M)
                other += bool(step and told and NAMES.get(step.group(1), step.group(1)) != told.group(1))
                if CUT.search(text):
                    cut += 1
                    what = words.split(">")[0].strip()
                    ended = at(row["timestamp"])
                    if "goes on" in text or any(began - 1 <= t <= ended for t in runs.get(row.get("sessionId"), [])):
                        kept.add(what)
                    lost += what not in kept
print("calls", calls)
print("cut", cut)
print("cut and its run lost", lost)
print("answered for another step", other)
