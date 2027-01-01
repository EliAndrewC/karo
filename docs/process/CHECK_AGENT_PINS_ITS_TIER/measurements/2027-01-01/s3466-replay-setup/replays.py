# The three figures of S3466's looks: python3 replays.py <start, YYYY-MM-DD...>. Over the transcripts of model-trial's replays begun since then: how
# many there are, in how many a verdict was refused on its section's hash, and in how many a tool said a settings file is missing. Writes nothing.
import glob
import json
import os
import re
import sys
from datetime import datetime

START = datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).astimezone()
# a case's own checkout, `<case>/<case's name>-<8 hex>` (case.rs, arm_checkout)
COPY = re.compile(r"/([^/]+)/\1-[0-9a-f]{8}$")
REFUSED = "plan-verdict: refused - section_sha256 does not match"
MISSING = re.compile(r"\.settings/\S+ is missing")


def said(row):
    content = (row.get("message") or {}).get("content")
    for block in content if isinstance(content, list) else []:
        if block.get("type") == "tool_result":
            inner = block.get("content") or ""
            yield from (inner if isinstance(inner, str) else "\n".join(b.get("text", "") for b in inner)).splitlines()


runs, refused, missing = 0, 0, 0
for path in glob.glob(os.path.expanduser("~/.claude/projects/*/*.jsonl")):
    if os.path.getmtime(path) < START.timestamp() or not re.search(r"-[0-9a-f]{8}$", os.path.dirname(path)):
        continue
    rows = [json.loads(line) for line in open(path) if line.startswith("{") and line.endswith("}\n")]
    first = next((r for r in rows if r.get("cwd") and r.get("timestamp")), None)
    if not first or not COPY.search(first["cwd"]) or datetime.fromisoformat(first["timestamp"].replace("Z", "+00:00")) < START:
        continue
    lines = [line for row in rows for line in said(row)]
    runs += 1
    refused += any(line.startswith(REFUSED) for line in lines)
    missing += any(line.startswith("/") and MISSING.search(line) for line in lines)
print(f"replays {runs}")
print(f"replays refused on the section's hash {refused}")
print(f"replays told a settings file is missing {missing}")
