# Counts the guards that ran and have no expected time, the estimates held, and the guards given one since a day.
import json
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parents[6]
rows = json.loads((root / ".settings/step-estimates.json").read_text())
since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
held = {r["step"][5:] for r in rows if r["step"].startswith("hook:")}
ran = set()
for f in (pathlib.Path.home() / ".claude/guard-log/guard-times").glob("*"):
    found = re.findall(rb"(?:PreToolUse|PostToolUse|SessionStart|UserPromptSubmit) ([a-z-]+-hooks)", f.read_bytes())
    ran.update(g.decode() for g in found if g != b"readme-hooks")
print(f"GUARDS WITHOUT {len(ran - held)}")
print(f"ESTIMATES {len(rows)}")
print(f"GUARDS GIVEN {sum(1 for r in rows if r['step'].startswith('hook:') and r['step'].endswith('-hooks') and r['on'] >= since)}")
