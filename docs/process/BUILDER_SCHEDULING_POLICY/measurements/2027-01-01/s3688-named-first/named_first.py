# The figures S3688 is looked at by: python3 -I named_first.py <since, UTC> [show]
# Of the coordinating session's final messages since then, those at whose end the priority's list lacked a task that the message says goes
# first, or that the GM's message asked for first by its id. The patterns are those of the rule (promise/first.rs, in the guard's questions
# crate), written again here; a quiet job under way, which the rule passes, and a closed task cannot be seen in the logs, so a count here is
# at most too high. A claim that names no task is counted beside them. The list at a past moment is read from the pool's log, which holds it before each change since 2026-12-26.
import bisect
import glob
import json
import os
import re
import subprocess
import sys

SINCE, SHOW = sys.argv[1][:19], len(sys.argv) > 2
COMMON = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
ROOT = os.path.dirname(COMMON).replace("/", "-")
LOGS = [p for p in glob.glob(os.path.expanduser(f"~/.claude/projects/{ROOT}/*.jsonl")) if os.path.getsize(p) > 1_000_000]

ID = re.compile(r"(?<!not )\b(?:F?(\d{3})(?:'s)?[ .](T\d+[a-z]?)|(S\d+[a-z]?))\b")
PLACE = r"(?:first in (?:line|the queue)|(?:at|to) the (?:front|top|head) of (?:the|your|our) (?:queue|line|list))\b"
FREE = r"(?:gets?|goes? to) the next free (?:\w+ )?(?:builder|place|tree)\b"
CLAIM = re.compile(rf"\b(?:{PLACE}|(?:goes|go|going) first\b|{FREE})", re.I)
PUT = re.compile(rf"\b(?:I(?:'m|'ve| am| have)? (?:\w+ )?(?:moving|moved|putting|put)\b.*?\b{PLACE}|(?:it|they|that|both|tasks?|fix(?:es)?)(?:'s|'re| is| are) (?:\w+ )?{PLACE}|still {PLACE}|{FREE})", re.I)
THING = re.compile(rf"\b(?:the|this|that|your) (?:[\w'-]+ ){{0,4}}?(?:work|fix(?:es)?|tasks?|changes?|repairs?|slowdowns?|bugs?|faults?|feature|jobs?|mends?|measurements?|speed-?ups?|pieces?|ports?|leaks?|cleanup|rework|overhaul|issues?|problems?)(?:(?:'s| is| are| will be| has been| was| goes?)(?: \w+)? {PLACE}| {FREE}| (?:goes|will go) first\b)", re.I)
BACK = re.compile(r"^\W*(?:and )?still\b|\b(?:it|they|them|that|this|these|those|both)\b", re.I)
NOT = re.compile(r"\b(?:would|could|might|if|should)\b", re.I)
DENIED = re.compile(r"n't\b|\b(?:not|never|no longer)\b", re.I)
FILED = re.compile(r"\bfiling\b", re.I)
ASK = re.compile(r"\b(?:do|start|work|prioriti[sz]e) (?:the )?(?:task )?(?:F?\d{3} ?\.?T\d+|S\d+)[a-z]?\b(?:,? (?:and )?(?:F?\d{3} ?\.?T\d+|S\d+)[a-z]?\b)*", re.I)
URGE = re.compile(r"\b(?:(?:move|put|must|should|ha(?:s|ve) to|needs? to|want|like|crucial(?:ly)?)\b.*?\b(?:first|next|now|front|top|ahead|prioriti[sz]ed?|happen|done)|(?:comes?|goes?) first|[TS]\d+[a-z]? (?:is )?(?:first|next)|(?:top|highest|high|a|the) priority|(?:takes?|has|have|gets?) priority|urgent(?:ly)?|bump\b.*?\bup|(?:before|above|ahead of) (?:anything|everything|all|the rest)|can(?:'t|not) wait|asap|as soon as possible|right away)\b", re.I)
WHY = re.compile(r"^\W*(?:why|what|how|did|does|has|have|is|was)\b", re.I)
OFF = re.compile(r"(?<!ca)n't\b|\bcan(?:'t|not)\b(?! wait)|\b(?:not|never|later|last|less|off|back|behind|after|once|until|hold|held|bottom|end|pause|stop|lower)\b|(?<!can't )(?<!cannot )\bwait\b|\bno (?:\w+ )?(?:priority|rush|hurry)\b", re.I)
CUT = re.compile(r"[,;:]\s+|\s-\s|\s(?=(?:but|so|because)\s)", re.I)
ONLY = re.compile(r"^(?:(?:and|or|then|task|the|also|both)\b|\W|F?\d{3}(?:'s)?[ .]T\d+[a-z]?\b|S\d+[a-z]?\b)*$", re.I)


def words(content):
    if isinstance(content, str):
        return content
    return "\n".join(b.get("text", "") for b in content or [] if b.get("type") == "text")


def sentences(text):
    text = re.sub(r"```.*?```", " ", text, flags=re.S).replace("\u2019", "'")
    text = re.sub(r'`[^`\n]*`|"[^"\n]*"', " ", text)
    for line in text.splitlines():
        if not line.strip().startswith(">"):
            yield [*re.findall(r"\S.*?(?:[.!?](?=[\s*])|$)", line)]


def ids(text):
    return [f"{a} {b}" if a else f"standalone {c}" for a, b, c in ID.findall(text)]


def clauses(s):
    # the parts of a sentence, a part of ids alone joined to the part before it that names one, else to the next
    out, ahead = [], ""
    for part in CUT.split(s):
        part = f"{ahead} {part}".strip()
        ahead = ""
        if ids(part) and ONLY.match(part):
            if out and ids(out[-1]):
                out[-1] += " " + part
            else:
                ahead = part
        else:
            out.append(part)
    return out + ([ahead] if ahead else [])


def asks(s):
    # the tasks the GM's sentence asks for first
    out, before = [], []
    if WHY.search(s):
        return out
    for part in clauses(s):
        named = ids(part)
        if not OFF.search(part):
            if URGE.search(part):
                out += named or (before if BACK.search(part) else [])
            else:
                out += [n for m in ASK.finditer(part) for n in ids(m[0])]
        before = named or before
    return out


lists, trees = {"standing": [], "run": []}, {}
for raw in open(f"{COMMON}/builder-pool.log", errors="replace"):
    if not re.search(r'"event":"(?:priority|take|release)"', raw):
        continue
    row = json.loads(raw)
    if row["event"] == "priority":
        lists.setdefault(row["list"], []).append((row["utc"][:19], row["was"]))
        continue
    key, _, tasks = str(row.get("detail", "")).partition(" ")
    for task in re.split(r"[,\s]+", tasks):
        trees.setdefault(f"{key.split('-')[0]} {task}", []).append((row["utc"][:19], row["event"]))
NOW = json.load(open(f"{COMMON}/pool-priority.json"))["tasks"]


def listed(at):
    out = set()
    for kind, rows in lists.items():
        after = bisect.bisect_right([utc for utc, _ in rows], at)
        out |= set(rows[after][1] if after < len(rows) else NOW if kind == "standing" else [])
    return out


def started(name, at):
    # whether it holds a tree then; one handed back unfinished waits again
    return [event for utc, event in trees.get(name, []) if utc <= at][-1:] == ["take"]


read = said = lacking = nameless = kept = worded = 0
for path in LOGS:
    asked, began = [], SINCE
    for raw in open(path, "rb"):
        turn = b'"type":"user"' in raw and b'"tool_result"' not in raw and b'"isMeta":true' not in raw
        if not turn and b'"human"' not in raw and b'"end_turn"' not in raw:
            continue
        row = json.loads(raw)
        at = row.get("timestamp", "")[:19]
        if at < SINCE:
            continue
        if row.get("type") == "user" and turn:
            began = at
        if row.get("type") != "assistant":
            part = row if row.get("type") == "user" else row.get("attachment") or {}
            body = (row.get("message") or {}).get("content") if part is row else part.get("prompt")
            if (part.get("origin") or {}).get("kind") == "human" and body:
                asked.append((at, words(body)))
            continue
        text = words(row["message"]["content"])
        if row["message"].get("stop_reason") != "end_turn" or not text.strip():
            continue
        read += 1
        found, missing = False, []
        for line in sentences(text):
            before = []
            for s in line:
                named = ids(s)
                says = CLAIM.search(s) if named else PUT.search(s) or THING.search(s)
                said_in = [c for c in clauses(s) if CLAIM.search(c)] or [s]
                before = named or before
                if not says or NOT.search(s) or not named and FILED.search(s) or all(DENIED.search(c) for c in said_in):
                    continue
                if not (named or BACK.search(s) and before):
                    # the list gained a name in this turn: the claim may be of that one
                    gained = bool(listed(at) - listed(began))
                    nameless, kept = nameless + 1, kept + (not gained)
                    if SHOW and not gained:
                        print(at, "(no task named)", s[:200])
                    continue
                found = True
                missing += [(n, s) for n in before if n not in listed(at) and not started(n, at)]
        for _, body in asked:
            for s in (s for line in sentences(body) for s in line):
                named = asks(s)
                if not ids(s) and not WHY.search(s) and re.search(r"prioriti[sz]e|front of the|come first|asap", s, re.I):
                    worded += 1
                    if SHOW:
                        print(at, "(GM, no task named)", s[:200])
                if named:
                    found = True
                    missing += [(n, "GM: " + s) for n in named if n not in listed(at) and not started(n, at)]
        said, lacking, asked = said + found, lacking + bool(missing), []
        for name, s in missing if SHOW else []:
            print(at, name, s[:200].replace("\n", " "))
print(f"final messages read: {read}; that say or were asked that a task goes first: {said}; with the list lacking it: {lacking}; claims that name no task: {nameless}, the list having gained none: {kept}; asks of the GM that name none: {worded}")
