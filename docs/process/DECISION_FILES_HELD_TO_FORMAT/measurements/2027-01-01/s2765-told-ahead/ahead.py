# How often make builder-checks is stopped by a test naming no rule, whether make rust-test had run on that test before, and how often
# rust-test now says so ahead: python3 -I ahead.py <since> [<until>] (UTC), over the builders' transcripts. It writes nothing.
import datetime, glob, json, os, re, sys


def when(text):
    at = datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))
    return at if at.tzinfo else at.replace(tzinfo=datetime.timezone.utc)


SINCE = when(sys.argv[1])
UNTIL = when(sys.argv[2]) if len(sys.argv) > 2 else datetime.datetime.now(datetime.timezone.utc)
REFUSED = re.compile(r"(\S+): \d+ tests? of the code citing \S+ names no rule of its card: (.*?)(?: - new or edited here| - its card|$)", re.M)
SAID = "rust-test: `make builder-checks` will stop"
runs, stopped, told, seen = [], 0, 0, set()
refused, could, no_test_run, written_later = [], 0, 0, 0
for f in glob.glob(os.path.expanduser("~/.claude/projects/-*--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f) < SINCE.timestamp():
        continue
    checks, tests, work, at_test, ran = {}, set(), [], 0, False
    for line in open(f, errors="replace"):
        if '"tool_use"' not in line and '"tool_result"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use":
                said = json.dumps(b.get("input") or {})
                cmd = b["input"].get("command", "") if b.get("name") == "Bash" else ""
                work.append(said)
                # a command may write the test and then run: what it holds itself is counted as written before its run
                if re.search(r"make\s[^\n|;]*builder-checks", cmd):
                    checks[b["id"]] = d.get("timestamp", "")
                elif re.search(r"make\s[^\n|;]*rust-test", cmd):
                    tests.add(b["id"])
                    ran, at_test = True, len(work)
            elif b.get("type") == "tool_result":
                i = b.get("tool_use_id")
                if i in seen or (i not in checks and i not in tests):
                    continue
                at = when(checks.get(i) or d.get("timestamp") or "1970-01-01")
                if not SINCE <= at < UNTIL:
                    continue
                seen.add(i)
                x = b.get("content") or ""
                x = x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)
                if i in tests:
                    told += SAID in x
                    continue
                runs.append(f)
                if "stopped before compiling" not in x:
                    continue
                stopped += 1
                if "names no rule of its card" not in x:
                    continue
                refused.append(f)
                names = {n.strip() for _, l in REFUSED.findall(x) for n in l.split(",") if n.strip()}
                before = "".join(work[:at_test])
                if not ran:
                    no_test_run += 1
                elif names and all(n in before for n in names):
                    could += 1
                else:
                    written_later += 1
sessions = len(set(runs))
print(f"{len(runs)} runs of make builder-checks in {sessions} sessions")
print(f"sessions in 100 refused for a test naming no rule {100 * len(set(refused)) / max(sessions, 1):.1f}")
print(f"runs in 100 stopped before compiling {100 * stopped / max(len(runs), 1):.1f}")
print(f"runs of make rust-test that said so ahead {told}")
print(f"of {len(refused)} refused runs: {could} with every test written before the session's last make rust-test, {written_later} with one not seen so, {no_test_run} with no make rust-test before")
