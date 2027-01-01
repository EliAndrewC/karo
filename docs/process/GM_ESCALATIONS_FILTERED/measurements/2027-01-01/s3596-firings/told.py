# Counts, in the coordinating session's transcripts since a time, the GM's prompts that were followed by the line on what an answer must hold.
# python3 told.py <since, UTC>
import glob, json, os, sys

since, seen = sys.argv[1], set()
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo/*.jsonl")):
    for line in open(path, errors="replace"):
        if "Before you send the GM your answer:" not in line or '"attachment"' not in line:
            continue
        rec = json.loads(line)
        said = rec.get("attachment") or {}
        if said.get("hookEvent") == "UserPromptSubmit" and rec.get("timestamp", "") >= since:
            seen.add(rec["timestamp"][:19])
print(f"TOLD {len(seen)}")
