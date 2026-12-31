# verdicts.py <since, UTC, as 2026-12-29T21:33:14>: each plan review that ended since then, by its own transcript's last line, beside the next
# `make decide` of the same task. A line opening `LOOK` is a second dispatch (or none said) with no edit of the task's file seen between
# the two or in that command: read it by hand, since an edit made by a script saved elsewhere is not seen.
import glob, json, os, re, sys
from collections import Counter, defaultdict
from datetime import datetime, timezone

since = sys.argv[1]
floor = datetime.fromisoformat(since).replace(tzinfo=timezone.utc).timestamp()


def text(c):
    return c if isinstance(c, str) else "".join(y.get("text", "") for y in c or [] if isinstance(y, dict))


decides, edits, reviews = defaultdict(list), defaultdict(list), []
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(path) < floor:
        continue
    first, last, end, calls = None, "", "", {}
    for line in open(path, errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        at, content = row.get("timestamp") or end, (row.get("message") or {}).get("content")
        end = at
        if first is None and row.get("type") == "user" and content:
            first = text(content)
        for x in content if isinstance(content, list) else []:
            if x.get("type") == "text" and row.get("type") == "assistant" and x["text"].strip():
                last = x["text"]
            elif x.get("type") == "tool_use":
                said = json.dumps(x["input"])
                if x["name"] in ("Edit", "Write") or re.search(r"sed -i|open\(|cat >|perl|tee", said):
                    for task in set(re.findall(r"\b(S\d+|T\d+)\.md", said)):
                        edits[task].append(at)
                asked = re.search(r"\bmake\b[^|;&\n]*\bdecide\b[^|;&\n]*\bT=(S\d+|T\d+)", x["input"].get("command", ""))
                if asked:
                    calls[x["id"]] = (at, asked[1])
            elif x.get("type") == "tool_result" and x.get("tool_use_id") in calls:
                began, task = calls.pop(x["tool_use_id"])
                out = text(x.get("content"))
                kind = "sent again" if re.search(r"^\s*(\d+:)?AGENT: plan-review", out, re.M) else "none sent"
                decides[task].append((began, kind))
    if first and "PLAN REVIEW" in first[:400] and end >= since:
        task, verdict = re.search(r"\b(S\d{2,}|T\d+)\b", first), re.search(r"\b(CLEAR|BLOCKED)\b", last)
        reviews.append((end, task and task[1], verdict and verdict[1], os.path.basename(path)))

count = Counter()
for end, task, verdict, name in sorted(reviews, key=lambda r: r[0]):
    after = [d for d in sorted(decides[task]) if d[0] > end]
    if not after:
        count["no later decide"] += 1
        continue
    began, kind = after[0]
    seen = any(end < e <= began for e in edits[task])
    key = kind if kind == "none sent" else kind + (", edited" if seen else ", LOOK")
    count[key] += 1
    if key.endswith("LOOK"):
        print("LOOK", task, verdict, end[:19], "->", began[:19], name)
print(len(reviews), "reviews ended;", dict(count))
