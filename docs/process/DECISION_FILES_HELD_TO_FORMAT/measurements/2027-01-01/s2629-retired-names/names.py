# The three figures of S2629's looks: python3 names.py. Over the tree it stands in: the places that still name a part of the retired close-out
# (outside histories, records, tests and the readers of past transcripts), the open tasks tagged for a retired procedure, and the process
# decisions in the new layout, which shows that the tree was read. Reads git, writes nothing.
import re
import subprocess

NAMES = (r"close-out-runner|verdict-apply|fix-reader|close-out\.js|close_out_dry|plan_procedure|make found-by\b"
         r"|procedure-(take|sort|hold|free|apply)\b|process-decision-conversion\.md")
# what tells of the past, or is a test's own text
PAST = re.compile(
    r"/history|/measurements/|/refs\.json$|^docs/process/(audits|reviewer-notes|CLOSE_OUT_RUN_BY_SCRIPT)/|^docs/process/claims-"
    r"|^docs/process/question-lists/types\.md$|^docs/records/|^docs/generated/|^specs/|^\.tooling/|^\.settings/usage-report\.toml$"
    r"|/tests/|/tests\.rs$|^tests/|/fixtures/|/measure_")
TAG = re.compile(r"\[procedure: (close-out|verdict-apply|process-decision-conversion|conversion)\]")


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=False).stdout


top = git("rev-parse", "--show-toplevel").strip()
places = [line for line in git("-C", top, "grep", "-n", "-I", "-E", NAMES).splitlines() if not PAST.search(line.split(":")[0])]
titles = git("-C", top, "grep", "-h", "-E", r"^(title:|- \[ \])", "--", "specs/open").splitlines()
tagged = [line for line in titles if TAG.search(line)]
decisions = git("-C", top, "ls-files", ":(glob)docs/process/*/ident.json").splitlines()
for line in places:
    print(line[:160])
print(f"places naming a retired part {len(places)}")
print(f"open tasks tagged for a retired procedure {len(tagged)}")
print(f"decisions in the new layout {len(decisions)}")
