# Which filings the ask of S3189 meets: python3 -I asked.py <the repository's root> [the last n standalone ones, 500]
# The two forms are those of rust/gate/crates/task_add/src/task_add/saving.rs.
import glob
import re
import sys

ROOT, LAST = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 500
LEAD = (
    r"(?<![\w.,:-])(?<!\b(?:in|at|by|of) )(?<!\b(?:for|the) )(?<!\b(?:over|last|past|than|each|to a) )"
    r"(?<!\b(?:after|every|under|first) )(?<!\bspanning )(?<!\bwithin )"
)
WHOSE = r"(?:(?:builders?|sessions?|agents?|processor|process|build|wall|clock)['’]?[ -])?"
MINUTES = re.compile(LEAD + r"\d[\d,]*(?:\.\d+)?(?:[ -]?" + WHOSE + r"(?:minutes?|min|hours?)| h)\b(?! or (?:more|over))", re.I)
TOKENS = re.compile(r"\d[\d,.]* ?(?:[km]|thousand|million)?(?: \w+)? tokens?\b|\d[\d.]* ?(?:%|percent) of (?:a|the|one) week", re.I)
SAVES = re.compile(r"Speed-up|Token-efficiency", re.I)


def read(path):
    text = open(path).read()
    head, _, body = text.partition("\n---\n")
    field = lambda k: (re.search(rf"^{k}: (.*)$", head, re.M) or [0, ""])[1]
    details = (re.search(r"\*\*Details\.\*\*\s*(.*?)(?=\n### |\Z)", body, re.S) or [0, ""])[1]
    said = " ".join([field("title"), field("description"), details]).replace("\n", " ")
    cost = MINUTES.search(said) or TOKENS.search(said)
    return field, said, cost


files = [f for d in ("open", "closed") for f in glob.glob(f"{ROOT}/specs/{d}/standalone-tasks/S*.md")]
files = sorted((f for f in files if re.search(r"/S\d+\.md$", f)), key=lambda f: int(re.search(r"S(\d+)\.md$", f)[1]))
count = dict(filings=0, asked=0, typed=0, cost=0)
for path in files[-LAST:]:
    field, said, cost = read(path)
    count["filings"] += 1
    if field("benefit") or field("perf"):
        continue
    typed = bool(SAVES.search(field("type")))
    if typed or cost:
        count["asked"] += 1
        count["typed"] += typed
        count["cost"] += bool(cost)
        words = said[max(0, cost.start() - 50) : cost.end() + 40] if cost else "-"
        print(field("id"), "|", field("type"), "|", field("title")[:90], "|", words)
print(count)
