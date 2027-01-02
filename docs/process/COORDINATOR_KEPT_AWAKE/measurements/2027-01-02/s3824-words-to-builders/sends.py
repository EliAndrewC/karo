"""Counts the words that desk helpers sent to builders at work since a moment, and those that reached none.

usage: sends.py <since, ISO> [<folder of the transcripts>]
SENT: messages of a desk helper to a builder's session: a name of a pool tree (b6-14, light2, pages3) or of a task or repair.
GUESSED: those refused, where that helper had not asked ListAgents who is there.
LOST: those taken by the tool that stand in no transcript of a pool tree.
REACHED: those that stand in one, which is where that builder reads it.
"""
import json
import re
import sys
from datetime import datetime
from pathlib import Path


def moment(utc):
    return datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


def rows(path, words):
    # A transcript's records whose line holds one of the words; a file swept away meanwhile has none.
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                if any(w in line for w in words):
                    try:
                        yield json.loads(line)
                    except ValueError:
                        pass
    except OSError:
        return


def parts(r):
    c = (r.get("message") or {}).get("content") if isinstance(r.get("message"), dict) else None
    return [b for b in c if isinstance(b, dict)] if isinstance(c, list) else []


since = moment(sys.argv[1])
root = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.home() / ".claude" / "projects"
TREE = r"(b|light|pages)\d+(-\w+)?"
BUILDER = rf"({TREE}|(run|standalone|check|main)-.*|\d{{3}}-T\d+.*|[SF]\d+.*)"

files = []
for p in root.glob("*/*.jsonl"):
    try:
        if p.stat().st_mtime >= since:
            files.append(p)
    except OSError:
        pass
sent = []
for p in files:
    with open(p, encoding="utf-8", errors="replace") as f:
        head = [f.readline() for _ in range(15)]
    if not any('"agentSetting":"session-desk"' in x for x in head):
        continue
    listed, waiting = False, {}
    for r in rows(p, ['"SendMessage"', '"ListAgents"', '"tool_result"']):
        for b in parts(r):
            if b.get("type") == "tool_use" and b.get("name") == "ListAgents":
                listed = True
            elif b.get("type") == "tool_use" and b.get("name") == "SendMessage":
                to, utc = str(b["input"].get("to")), r.get("timestamp")
                if utc and moment(utc) >= since and re.fullmatch(BUILDER, to):
                    waiting[b["id"]] = (utc, to, str(b["input"].get("message")), listed)
            elif b.get("tool_use_id") in waiting:
                taken = '"success":true' in json.dumps(b.get("content")).replace("\\", "")
                sent.append((*waiting.pop(b["tool_use_id"]), taken))
pool = [p for p in files if re.search(rf"-worktrees-(b|light|pages)\d+$", p.parent.name)]
came = []
for p in pool if any(s[4] for s in sent) else []:
    for r in rows(p, ["<cross-session-message"]):
        a = r.get("attachment") or {}
        came.append(json.dumps(a.get("prompt") or (r.get("message") or {}).get("content") or "", ensure_ascii=False))
guessed = [s for s in sent if not s[4] and not s[3]]
taken = [s for s in sent if s[4]]
reached = [s for s in taken if any(json.dumps(s[2][:60], ensure_ascii=False)[1:-1] in c for c in came)]
lost = [s for s in taken if s not in reached]
for name, found in [("SENT", sent), ("GUESSED", guessed), ("LOST", lost), ("REACHED", reached)]:
    print(f"{name} {len(found)}: {' '.join(f'{s[0][:16]}={s[1]}' for s in sorted(found))}")
