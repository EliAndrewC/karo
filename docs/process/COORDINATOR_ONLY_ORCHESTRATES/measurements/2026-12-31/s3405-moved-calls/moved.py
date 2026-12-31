# Counts what became of the coordinating session's foreground Bash calls that Claude Code moved to the background: whose end opened a turn.
# Run: make look-script SCRIPT=<this file> ARGS="<since, ISO UTC> [<until>]"   (reads the main session's transcripts of ~/.claude/projects/-karo)
import glob, json, os, re, sys
from datetime import datetime, timezone

SOON = 45  # seconds: the longest wait of the hook, `ending::MOST`
LONG = 2  # seconds a message may stand while a moved call is held, before it counts as held up
since = sys.argv[1]
until = sys.argv[2] if len(sys.argv) > 2 else "9999"


def at(t):
    return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()


floor = datetime.fromisoformat(since.replace("Z", "+00:00"))
floor = (floor if floor.tzinfo else floor.replace(tzinfo=timezone.utc)).timestamp()
sent, moved, end, opened, words = {}, {}, {}, set(), []
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo/*.jsonl")):
    if os.path.getmtime(path) < floor:
        continue
    for line in open(path, errors="replace"):
        # a cheap look before the parse: the files are hundreds of megabytes
        if not any(w in line for w in ('"tool_use"', '"queue-operation"', "timedOutAfterMs", "<task-notification>")):
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        t = r.get("timestamp") or ""
        if r.get("isSidechain") or not since <= t < until:
            continue
        kind, content = r.get("type"), (r.get("message") or {}).get("content")
        if kind == "assistant":
            for b in content or []:
                if b.get("type") == "tool_use":
                    sent[b["id"]] = at(t)
        elif kind == "queue-operation" and r.get("operation") == "enqueue":
            said = r.get("content") or ""
            call = re.search(r"<tool-use-id>(\w+)<", said)
            if call:
                end.setdefault(call.group(1), at(t))
            elif not said.startswith("<task-notification>"):
                words.append(at(t))
        elif kind == "user" and isinstance(content, str):
            call = content.startswith("<task-notification>") and re.search(r"<tool-use-id>(\w+)<", content)
            if call:
                opened.add(call.group(1))
        elif kind == "user" and isinstance(r.get("toolUseResult"), dict) and "timedOutAfterMs" in r["toolUseResult"]:
            for b in content:
                if b.get("type") == "tool_result":
                    moved[b["tool_use_id"]] = (at(t), r["toolUseResult"]["timedOutAfterMs"] / 1000)

known = [c for c in moved if c in sent and c in end]
# from the move itself, which is the call's timeout after it was sent, whatever the hook then waited
gap = {c: end[c] - sent[c] - moved[c][1] for c in known}
woke = [c for c in known if c in opened]
held = [w for w in words if any(sent[c] < w < moved[c][0] - LONG and moved[c][0] - sent[c] > moved[c][1] + LONG for c in known)]
print(f"moved {len(moved)}, with an end {len(known)}; ends that opened a turn {len(woke)}, their seconds after the move: {sorted(round(gap[c]) for c in woke)}")
print(f"ENDED SOON AND OPENED A TURN {sum(gap[c] <= SOON for c in woke)}")
print(f"MESSAGES HELD UP {len(held)}")
print(f"ENDED IN THE HOOK {round(100 * sum(end[c] < moved[c][0] for c in known) / max(1, len(known)))} of a hundred moved")
