# The three figures of S3478's looks: python3 trials.py <start, YYYY-MM-DDTHH:MM:SSZ>. Over the transcripts since then: the most replays of a
# model-trial that ran at once, the sessions whose dear trial was held and never started, and the sessions told a trial's price. Writes nothing.
import glob
import json
import os
import re
import sys
from datetime import datetime


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


START = at(sys.argv[1])
# a case's own checkout, `<case>/<case's name>-<8 hex>` (case.rs, arm_checkout)
COPY = re.compile(r"/([^/]+)/\1-[0-9a-f]{8}$")
PRICED = re.compile(r"^\d+ run\(s\) to start, at most \d+ at once: about ")


def results(row):
    content = (row.get("message") or {}).get("content")
    for block in content if isinstance(content, list) else []:
        if block.get("type") == "tool_result":
            inner = block.get("content") or ""
            yield from (inner if isinstance(inner, str) else "\n".join(b.get("text", "") for b in inner)).splitlines()


ends, held, priced = [], set(), set()
for path in glob.glob(os.path.expanduser("~/.claude/projects/*/*.jsonl")):
    if not os.path.exists(path) or os.path.getmtime(path) < START:
        continue
    times, cwd, last = [], "", ""
    for line in open(path, errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        cwd = cwd or row.get("cwd") or ""
        if row.get("timestamp") and at(row["timestamp"]) >= START:
            times.append(at(row["timestamp"]))
            if "run(s) to start" in line or "NOTHING IS STARTED" in line:
                for said in results(row):
                    if PRICED.match(said):
                        priced.add(path)
                        last = "started"
                    if said.startswith("NOTHING IS STARTED: a trial of a point"):
                        last = "held"
    if last == "held":
        held.add(path)
    if COPY.search(cwd) and times:
        ends += [(min(times), 1), (max(times), -1)]
most = now = 0
for _, step in sorted(ends):
    now += step
    most = max(most, now)
print(f"replays at once {most}")
print(f"dear trials held and not started {len(held)}")
print(f"sessions told a trial's price {len(priced)}")
