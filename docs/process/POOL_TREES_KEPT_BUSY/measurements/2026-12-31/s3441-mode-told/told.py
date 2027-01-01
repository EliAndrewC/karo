"""Whether the main session was told the mode of work after each summary, and how often it was told one it had already, since the UTC time given."""
import glob
import json
import os
import sys
from datetime import datetime

since = sys.argv[1] if len(sys.argv) > 1 else ""
WORDS = "MODE OF WORK: "


def at(row):
    return datetime.fromisoformat(row["timestamp"].replace("Z", "+00:00")).timestamp()


untold = again = told = summaries = 0
# the main session's transcripts stand under the checkout's own name, a builder's or a headless session's under its tree's
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo/*.jsonl")):
    cuts, said, last = [], [], None
    for line in open(path, encoding="utf-8"):
        if WORDS not in line and "compact_boundary" not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("timestamp", "") < since:
            continue
        if row.get("subtype") == "compact_boundary":
            cuts.append(at(row))
            continue
        hook = row.get("attachment") or {}
        text = str(hook.get("content") or hook.get("stdout") or "")
        name = hook.get("hookName", "")
        if hook.get("type") != "hook_success" or WORDS not in text:
            continue
        mode = text[text.index(WORDS):].split("but for the soft cap")[0]
        if name.startswith("SessionStart"):
            said.append(at(row))
        elif name.startswith("UserPromptSubmit") and mode == last:
            again += 1
        last = mode
        told += 1
    summaries += len(cuts)
    untold += sum(not any(abs(s - c) < 60 for s in said) for c in cuts)
print(f"summaries with no mode told: {untold}")
print(f"the same mode told again at a prompt: {again}")
print(f"times the mode was told: {told}")
print(f"summaries: {summaries}")
