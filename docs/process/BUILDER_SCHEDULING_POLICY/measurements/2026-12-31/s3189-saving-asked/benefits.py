# The figures S3189 is looked at by: python3 -I benefits.py <root> without | with | said
#   without  open Speed-up and Token-efficiency tasks with no benefit
#   with     of the last 300 standalone tasks filed, those not tagged performance work that hold a benefit
#   said     the last 20 finished tasks that said a saving in figures, for a reader to lay beside what came
import glob
import re
import sys

ROOT, WHAT = sys.argv[1], sys.argv[2]


def head(path):
    return open(path).read().partition("\n---\n")[0]


def field(text, key):
    found = re.search(rf"^{key}: (.*)$", text, re.M)
    return found[1] if found else ""


def held(text):
    return field(text, "benefit") or "[benefit: " in field(text, "title")


def number(path):
    return int(re.search(r"/S(\d+)[a-z]?\.md$", path)[1])


opened = glob.glob(f"{ROOT}/specs/open/standalone-tasks/S*.md") + glob.glob(f"{ROOT}/specs/open/features/*/tasks/*.md")
closed = glob.glob(f"{ROOT}/specs/closed/standalone-tasks/S*.md")
if WHAT == "without":
    texts = map(head, opened)
    print("without a benefit:", sum(bool(re.search("Speed-up|Token-efficiency", field(t, "type"), re.I)) and not held(t) for t in texts))
elif WHAT == "with":
    alone = sorted((p for p in opened + closed if "/standalone-tasks/" in p), key=number)[-300:]
    print("with a benefit:", sum(bool(held(t)) and not field(t, "perf") for t in map(head, alone)))
else:
    for path in [p for p in sorted(closed, key=number) if re.match(r"\d", field(head(p), "benefit"))][-20:]:
        print(path.split("/")[-1][:-3], "|", field(head(path), "benefit"), "|", field(head(path), "title")[:100])
