# The three figures of 532 T43's looks: python3 worked.py <start, ISO UTC>. Of the sessions' Bash calls since then that write by git in a
# folder of the laptop's shared one, named in the command: how many in a worked project's folder were refused as the GM's, how many
# elsewhere there ran, and how many in a worked project's folder there were at all. Reads the transcripts and the project list, writes nothing.
import glob
import json
import os
import re
import sys
import tomllib
from datetime import datetime

START = sys.argv[1]
SINCE = datetime.fromisoformat(START.replace("Z", "+00:00")).timestamp()
ROOT = os.path.abspath(__file__).split("/docs/process/")[0]
LIST = tomllib.load(open(f"{ROOT}/.settings/project/projects.toml", "rb"))
SHARED = LIST["shared"]
WORKED = {LIST["projects"][n]["folder"] for n in (LIST["factory"], LIST["other"]) if n}
WRITES = "add|am|branch -[dDmMcCf]|cherry-pick|commit|fetch|merge|mv|pull|push|reset|restore|revert|rm|switch|update-ref"
PLACE = re.escape(SHARED) + r"(?:/([\w.-]+))?"
GIT = re.compile(rf"(?:\bgit -C [\"']?{PLACE}\S*|\bcd [\"']?{PLACE}\S* *(?:&&|;) *git) (?:{WRITES})\b")
# a heredoc's text and a quoted sentence are mentions
TOLD = re.compile(r"<<-?\s*[\"']?(\w+)[\"']?.*?^\s*\1$|'[^']*\s[^']*'|\"[^\"]*\s[^\"]*\"", re.S | re.M)

calls, answers = {}, {}
for path in glob.glob(os.path.expanduser("~/.claude/projects/*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(path) < SINCE:
        continue
    for line in open(path, errors="replace"):
        if SHARED not in line and "HOST_GIT_OK" not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        content = (row.get("message") or {}).get("content")
        if row.get("timestamp", "") < START or not isinstance(content, list):
            continue
        for part in content:
            if part.get("type") == "tool_use" and part.get("name") == "Bash":
                found = GIT.search(TOLD.sub("", part["input"].get("command", "")))
                if found:
                    calls[part["id"]] = found.group(1) or found.group(2) or ""
            elif part.get("type") == "tool_result":
                answers[part["tool_use_id"]] = str(part.get("content"))

held = {k for k in calls if "BLOCKED (repo-safety)" in answers.get(k, "")}
worked = {k for k, folder in calls.items() if folder in WORKED}
# a copy of gm-assistant takes git by its own rule, so its calls are not told apart here
elsewhere = {k for k, folder in calls.items() if folder not in WORKED and folder != "gm-assistant"}
print(f"worked folders refused: {len(worked & held)}")
print(f"other folders written: {len([k for k in elsewhere - held if 'BLOCKED' not in answers.get(k, '')])}")
print(f"worked folders used: {len(worked)}")
