# What stood in the next test run of a session once make builder-checks had stopped on missing citations alone, red or green, and the
# seconds each took: python3 -I next.py <since> <until> [show] (UTC), over the builders' transcripts and the event log. It writes nothing.
import collections, datetime, glob, json, os, re, statistics, sys


def when(text):
    at = datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))
    return (at if at.tzinfo else at.replace(tzinfo=datetime.timezone.utc)).timestamp()


SINCE, UNTIL = when(sys.argv[1]), when(sys.argv[2])
KINDS = ("names no rule of its card", "cites no process decision")
# what another of the checks that compile nothing says as it refuses
OTHERS = re.compile(r"md-size: |SUITE ON NO ROSTER|^(make-lists|feature-sets|merge-rules|pipe-race|tool-signals|rust-tooling): |the conflict|CONFLICT", re.M)
RED = re.compile(r"test result: FAILED|^error(\[E\d+\])?: (?!PreToolUse)|crate\(s\) failed test", re.M)
GREEN = re.compile(r"test clean on|no test picked")
count, seen, after, stops, mends = collections.Counter(), set(), [], [], []
for f in glob.glob(os.path.expanduser("~/.claude/projects/-*--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f) < SINCE:
        continue
    calls, waits, stopped = {}, None, None
    for line in open(f, errors="replace"):
        if '"tool_use"' not in line and '"tool_result"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                cmd = b["input"].get("command", "")
                if d.get("timestamp") and re.search(r"make\s[^\n|;]*(builder-checks|rust-test)", cmd):
                    calls[b["id"]] = (when(d["timestamp"]), "builder-checks" in cmd)
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls and b["tool_use_id"] not in seen:
                seen.add(b["tool_use_id"])
                at, checks = calls[b["tool_use_id"]]
                if stopped and checks:
                    mends.append(at - stopped)
                    stopped = None
                x = b.get("content") or ""
                x = x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)
                if "PreToolUse:Bash hook error" in x:
                    continue
                if waits and "stopped before compiling" not in x and (RED.search(x) or GREEN.search(x)):
                    red = bool(RED.search(x))
                    after.append(red)
                    if len(sys.argv) > 3:
                        print("red" if red else "green", f[-60:], (RED.search(x) or GREEN.search(x)).group(0))
                    waits = None
                if not (checks and SINCE <= at < UNTIL):
                    continue
                count["runs"] += 1
                if "stopped before compiling" not in x:
                    continue
                count["stopped before compiling"] += 1
                said = [p for p in re.findall(r"^check-process-idents: (.*)", x, re.M) if not re.match(r"written:|no problem|\d+ problem", p)]
                if any(k in p for p in said for k in KINDS):
                    count["a citation missing"] += 1
                    if all(any(k in p for k in KINDS) for p in said) and not OTHERS.search(x):
                        count["citations alone"] += 1
                        stops.append(when(d["timestamp"]) - at)
                        waits, stopped = True, when(d["timestamp"])
    count["no later test run seen"] += bool(waits)
for k, n in count.items():
    print(f"{n} {k}")
print(f"the next test run: {sum(after)} red, {len(after) - sum(after)} green")
print(f"a stop's call: median {statistics.median(stops):.1f} s, and to the start of the next run {statistics.median(mends):.1f} s")
spent = collections.defaultdict(list)
for f in glob.glob("/karo/.git/karo-events/*.jsonl"):
    if os.path.getmtime(f) < SINCE:
        continue
    for line in open(f, errors="replace"):
        if '"builder-checks"' not in line or '"Phase"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("make") == "builder-checks" and SINCE <= when(d["t0"]) < UNTIL:
            spent[d.get("src"), d["step"]].append(when(d["t1"]) - when(d["t0"]))
for (src, step), s in sorted(spent.items(), key=lambda kv: -sum(kv[1]))[:12]:
    print(f"step {src} {step}: {len(s)} lines, median {statistics.median(s):.1f} s, mean {statistics.mean(s):.1f}, {sum(s) / 60:.0f} min in all")
