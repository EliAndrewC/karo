# Counts the coordinating session's agents that fell silent at work past 20 minutes, those of them no watchdog line named, and those named that went on by themselves.
import datetime, functools, glob, json, os, re, sys

START = datetime.datetime.strptime(sys.argv[1], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc).timestamp()
NOW = datetime.datetime.now(datetime.timezone.utc).timestamp()
LATE = 1200  # the bound of 900 s, a check's minute and the session's own minute of quiet, with room
ROOT = os.path.expanduser("~/.claude/projects/")


def when(s):
    return datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def rows(path):
    for line in open(path, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            pass


def messages(path):
    # (time, whether the agent was at work after it, whether it is the harness's word that the agent was stopped)
    for r in rows(path):
        if r.get("type") not in ("user", "assistant", "api-request") or not r.get("timestamp"):
            continue
        body = (r.get("message") or {}).get("content")
        kinds = [b.get("type") for b in body if isinstance(b, dict)] if isinstance(body, list) else []
        cut = r["type"] == "user" and "[Request interrupted by user" in json.dumps(body)[:80]
        over = cut or r.get("toolEndsTurn") is True or (r["type"] == "assistant" and "tool_use" not in kinds)
        yield when(r["timestamp"]), not over, cut


@functools.cache
def ended(session):
    # the agents whose end the session was told
    if not os.path.exists(session):
        return set()
    return {i for l in open(session, errors="replace") if "<task-id>" in l for i in re.findall(r"<task-id>(\w+)</task-id>", l)}


named = {}
for l in rows("/karo/.git/karo-lane/watchdog.jsonl"):
    for f in l.get("found") or []:
        if l.get("event") == "wake" and f.get("kind") == "agent-silent" and l["t"] >= START:
            named.setdefault(f["evidence"]["agent"], []).append(l["t"])
silent, unnamed, went_on = [], 0, 0
for project in ("-karo", "-karo--worktrees-coordinator"):
    for path in glob.glob(ROOT + project + "/*/subagents/**/agent-*.jsonl", recursive=True):
        if os.path.getmtime(path) < START:
            continue
        agent = os.path.basename(path)[6:-6]
        session = path.split("/subagents/")[0] + ".jsonl"
        session_end = os.path.getmtime(session) if os.path.exists(session) else 0
        said = list(messages(path))
        # a silence at the transcript's end lasts while the session lived on and was told no end of the agent
        if said and said[-1][1] and agent not in ended(session):
            said.append((min(NOW, session_end), False, True))
        for (a, busy, _), (b, _, cut) in zip(said, said[1:]):
            if busy and a >= START and b - a > LATE:
                silent.append((round(b - a), agent, "stopped or never went on" if cut else "went on"))
                unnamed += not any(a <= t <= b for t in named.get(agent, []))
        for t in named.get(agent, []):
            after = [m for m in said if m[0] > t]
            went_on += bool(after) and not after[0][2]
for s in sorted(silent, reverse=True)[:20]:
    print("silent", *s)
print(f"agents silent at work past 20 minutes: {len(silent)}")
print(f"of them named by no line: {unnamed}")
print(f"named that went on by themselves: {went_on}")
print(f"named: {sum(map(len, named.values()))}")
