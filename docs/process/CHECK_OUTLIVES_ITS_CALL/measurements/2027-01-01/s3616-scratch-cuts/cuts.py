"""Counts the builders' own calls of `make scratch-build` since a time, from the transcripts, and what became of those cut by a time limit.

    python3 -I cuts.py <from UTC>

As `2026-12-31/s3406-suite-cuts/cuts.py`, for this target: a cut call is kept where its run went on, by what it said or by a `run-start`
of the keeper's during it. A third word (any) lists each cut call.
"""
import glob, json, os, re, subprocess, sys
from datetime import datetime, timezone

lo = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
ROOT = os.path.expanduser("~/.claude/projects/")
ASKED = re.compile(r"(?:^|[;&|(]\s*|\btimeout (?:-\S+ )*\d+\w? |\s)make\b[^|;&\n]*\bscratch-build\b[^|;&\n]*")
CUT = re.compile(r"Exit code (?:124|143)\b|^(?:[A-Za-z_]+[ =:]{1,2})?(?:124|143)$|last-run: this call was stopped", re.M)
KILLED = "was stopped after reaching its background time limit"
ENDED = "check was stopped before its end"


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


def words_of(content):
    if isinstance(content, list):
        content = "\n".join(p.get("text", "") for p in content if isinstance(p, dict))
    return content or ""


common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
runs = {}
for path in glob.glob(common + "/karo-events/*.jsonl"):
    if os.path.getmtime(path) >= lo:
        for line in open(path, errors="replace"):
            if '"run-start"' in line and '"scratch-build"' in line:
                row = json.loads(line)
                runs.setdefault(row.get("sid"), []).append(at(row["t0"]))
calls = cut = lost = early = 0
for path in sorted(glob.glob(ROOT + "-karo--worktrees-*/**/*.jsonl", recursive=True)):
    try:
        if os.path.getmtime(path) < lo:
            continue
        lines = open(path, errors="replace").read().splitlines()
    except FileNotFoundError:  # swept while this ran
        continue
    asked, ends, said, sid = {}, {}, {}, None
    for line in lines:
        if "scratch-build" not in line and not any(i in line for i in asked):
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        sid = row.get("sessionId") or sid
        if row.get("type") == "queue-operation" and KILLED in str(row.get("content")):
            told = re.search(r"<tool-use-id>(\w+)<", row["content"])
            if told and told.group(1) in asked:
                ends.setdefault(told.group(1), at(row["timestamp"]))
        parts = (row.get("message") or {}).get("content")
        for part in parts if isinstance(parts, list) and "timestamp" in row else []:
            if not isinstance(part, dict):
                continue
            if part.get("type") == "tool_use" and part.get("name") == "Bash":
                found = ASKED.search(part["input"].get("command", ""))
                if found and at(row["timestamp"]) >= lo:
                    asked[part["id"]] = (found.group(0).split(">")[0].strip(), at(row["timestamp"]))
            elif part.get("type") == "tool_result" and part.get("tool_use_id") in asked:
                text = words_of(part.get("content"))
                if "hook error" in text or text.startswith("BLOCKED"):  # refused by a guard: it never ran
                    del asked[part["tool_use_id"]]
                    continue
                said[part["tool_use_id"]] = text
                if CUT.search(text) and "the hand-in goes on" not in text:
                    ends.setdefault(part["tool_use_id"], at(row["timestamp"]))
    kept = set()
    for i, (words, began) in asked.items():
        calls += 1
        early += ENDED in said.get(i, "")
        if i not in ends:
            continue
        cut += 1
        if "goes on" in said.get(i, "") or any(began - 1 <= t <= ends[i] for t in runs.get(sid, [])):
            kept.add(words)
        lost += words not in kept
        if len(sys.argv) > 2:
            print(datetime.fromtimestamp(began, timezone.utc).strftime("%m-%dT%H:%M:%SZ"), round((ends[i] - began) / 60, 1), "min", "kept" if words in kept else "lost", path.split("/")[-1][:8], words[:90])
print("calls", calls)
print("cut", cut)
print("run ended under a call that followed it", early)
print("cut and its run lost", lost)
