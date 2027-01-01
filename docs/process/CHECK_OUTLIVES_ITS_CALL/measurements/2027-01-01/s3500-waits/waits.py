"""Tells what the builders of the named tasks waited for, from their transcripts, and what following a cut make cost.

    python3 -I waits.py <from UTC> <to UTC> <task> ...

A wait is a call that holds for a run begun before it (`tail --pid=`, a sleep, `make wait-reply`), or a make whose call was cut while its
check went on. Each is counted whole, by what it was for. A make cut and asked again at the very next call is what following costs: the
seconds between the two calls. Where the second ask followed another run, the lines say what came between.
"""
import collections, glob, json, os, re, sys
from datetime import datetime

at = lambda t: datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
lo, hi, tasks = at(sys.argv[1]), at(sys.argv[2]), set(sys.argv[3:])
MADE = re.compile(r"\bmake\s+(rust-test|builder-checks|rust-recheck|crate-checks|builder-done|lint-fix|decide|hooks-test|doc-checks)\b")
RUN = re.compile(r"kill -- -(\d+)")
WAIT = re.compile(r"--pid|(?:^|[;&\n]\s*)sleep\s+\d\d|wait-reply|\buntil\s|kill -0")
OF = [("the plan review", r"wait-reply"), ("its own coverage run", r"rust-recheck|-cov"), ("a build of its own", r"build|target/|cargo|-opt"), ("its own timing, script or read", r"")]


def text(c):
    return "\n".join(p.get("text", "") for p in c if isinstance(p, dict)) if isinstance(c, list) else c or ""


mins, n = collections.Counter(), collections.Counter()
direct, other = [], []
for path in glob.glob(os.path.expanduser("~/.claude/projects/-karo--worktrees-*/*.jsonl")):
    if os.path.getmtime(path) < lo:
        continue
    calls, task = {}, None
    for line in open(path, errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        parts = (row.get("message") or {}).get("content")
        if task is None and row.get("type") == "user":
            brief = re.search(r"BUILDER-BRIEF (\S+) (\S+)", text(parts))
            number = brief and re.match(r"\d+", brief[1])
            task = "" if not brief else f"F{number[0]}.{brief[2]}" if number else brief[2]
        for part in parts if isinstance(parts, list) and "timestamp" in row else []:
            if isinstance(part, dict) and part.get("type") == "tool_use" and part["name"] == "Bash":
                calls[part["id"]] = [at(row["timestamp"]), None, part["input"].get("command", ""), part["input"].get("description", ""), ""]
            elif isinstance(part, dict) and part.get("type") == "tool_result" and part.get("tool_use_id") in calls:
                calls[part["tool_use_id"]][1::3] = at(row["timestamp"]), text(part.get("content"))
    if task not in tasks:
        continue
    done = [c for c in calls.values() if c[1] and lo <= c[0] <= hi]
    for i, (began, ended, command, why, answer) in enumerate(done):
        made = MADE.search(command)
        if made and "goes on" in answer:
            kind = "a cut make " + made[1]
            for j, later in enumerate(done[i + 1 :]):
                again = MADE.search(later[2])
                if again and again[1] == made[1]:
                    if j == 0:
                        direct.append(max(0, later[0] - ended))
                    a, b = RUN.search(answer), RUN.search(later[4])
                    if a and b and a[1] != b[1]:
                        other.append((task, made[1], j, later[2][:110].replace("\n", ";")))
                    break
        elif WAIT.search(command) and ended - began >= 3:
            kind = next(k for k, r in OF if re.search(r, command + why))
        else:
            continue
        mins[kind] += (ended - began) / 60
        n[kind] += 1
for kind, m in mins.most_common():
    print(f"{m:6.1f} min {n[kind]:4d} calls  {kind}")
direct.sort()
print(f"cut and asked again at the next call: {len(direct)}, {sum(direct) / 60:.1f} min between the calls in all, middle {direct[len(direct) // 2] if direct else 0:.0f} s")
print("asked again and another run followed:", len(other))
for line in other:
    print(" ", *line)
