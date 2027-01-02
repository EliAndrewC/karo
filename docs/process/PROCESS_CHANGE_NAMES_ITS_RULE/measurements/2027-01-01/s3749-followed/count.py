# Counts, over every process rule, the earlier attempts `make rule-history` gives to read first: by headings alone, and with the tasks that an
# entry at the rule says it follows, taken from every entry that names the rule or from those whose heading does. Then asks the command itself
# of the 20 rules last written of that have one, and counts what it leaves out. Words: the day from which entries at such rules are counted.
import glob
import re
import subprocess
import sys

IDS = re.compile(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)\b|\b(S\d+[a-z]?)\b")
FOLLOWS = re.compile(r"\bfurther\s+attempt\s+(?:after|at)\s+(.*?)(?:not\s+enough|[.:;]\s|\n- |\Z)", re.S | re.I)


def tasks(text):
    out = set()
    for m in IDS.finditer(" ".join(text.split())):
        out |= {m[3]} if m[3] else {f"{m[1]} {t}" for t in m[2].split(", ")}
    return out


def names(ident, text):
    cited = set(re.findall(r"(?<!\w)([A-Z][A-Z0-9_]*\.\w+)", text))
    return cited | {f"{ident}.{w}" for w in re.findall(r"`(\w+)`", text)}


entries = []
for path in sorted(glob.glob("docs/process/*/history/*.md") + glob.glob("docs/process/*/history.md")):
    ident = path.split("/")[2]
    for part in re.split(r"(?m)^## ", open(path).read())[1:]:
        head = part.split("\n")[0]
        entries.append({
            "head": head, "ident": ident, "day": max(re.findall(r"\b20\d\d-\d\d-\d\d\b", head), default=""),
            "from": tasks(head) | set(re.findall(r"\bRN-\d+\b", head)), "at_head": names(ident, head), "at_all": names(ident, part),
            "after": set().union(*[tasks(w) for w in FOLLOWS.findall(part)]),
        })
notes = {}
for path in glob.glob("docs/process/reviewer-notes/*.md"):
    for m in re.finditer(r"<!-- item: (RN-\d+) -->(.*?)(?=<!-- item: |\Z)", open(path).read(), re.S):
        notes[m[1]] = tasks(m[2])
rules = [f"{p.split('/')[2]}.{r}" for p in glob.glob("docs/process/*/CLAUDE.md") for r in re.findall(r"(?m)^- `(\w+)`", open(p).read())]

now = by_all = by_head = 0
having = {}
for rule in rules:
    naming = [e for e in entries if rule in e["at_all"]]
    shared = set().union(*[e["from"] for e in naming])
    for note in [s for s in shared if s.startswith("RN-")]:
        shared = shared | notes.get(note, set())
    rest = [e for e in entries if rule not in e["at_all"] and not e["from"] & shared]
    now += len(entries) - len(rest)
    every = set().union(*[e["after"] for e in naming])
    own = set().union(*[e["after"] for e in naming if rule in e["at_head"]])
    by_all += sum(bool(e["from"] & every) for e in rest)
    found = [e for e in rest if e["from"] & own]
    by_head += len(found)
    if found:
        having[rule] = (max(e["day"] for e in naming), found)
print(f"rules {len(rules)}, entries {len(entries)}; by headings alone {now}; more by every entry {by_all}, by headings {by_head}, at {len(having)} rules")
print(f"ADDED {100 * by_head / now:.1f}")

left = 0
for rule in sorted(having, key=lambda r: having[r][0], reverse=True)[:20]:
    said = subprocess.run(["make", "-s", "rule-history", f"RULE={rule}"], capture_output=True, text=True, check=True).stdout
    first = said.split("\nTO READ FIRST")[1].split("\nNEAR")[0]
    missing = [e["head"] for e in having[rule][1] if f"- {e['ident']}: {e['head']} [" not in first]
    left += len(missing)
    if missing:
        print("left out at", rule, missing)
print(f"LEFT_OUT {left}")
day = sys.argv[1][:10] if len(sys.argv) > 1 else "2027-01-01"
print("USED", sum(e["day"] >= day and bool(e["at_head"] & set(having)) for e in entries))
