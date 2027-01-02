# Counts the open standalone titles whose wait clause naming only tasks stands where no tool reads it, the builders' reports since <start> that
# tell of such a refusal, and the commits of staging that added a waits-on line: python3 look.py <start, UTC>
import glob
import os
import re
import subprocess
import sys
from datetime import datetime

START = sys.argv[1]
ID = r"(?:S\d+|F\d+(?:\.T\d+[a-z]?)?|(?:\d+ )?T\d+[a-z]?(?:-T\d+)?)"
NAMES = re.compile(rf"\(waits: (?:a full day after )?{ID}(?:(?:, and |, | and ){ID})*(?: lands?)?\)")


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, errors="replace").stdout


def misplaced(title):
    for m in NAMES.finditer(title):
        tagged = re.fullmatch(r"(?:\[[^\]]*\] +)*", title[: m.start()])
        quoted = title[: m.start()].endswith(("`", '"', "'"))
        if not (tagged or quoted or not title[m.end() :].strip()):
            return True
    return False


count = 0
for line in git("grep", "-h", "-E", r"^title: .*\(waits: ", "staging", "--", "specs/open/standalone-tasks").splitlines():
    count += misplaced(line[len("title: ") :].strip().strip("\"'"))
common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
since = datetime.fromisoformat(START.replace("Z", "+00:00")).timestamp()
told = 0
for path in glob.glob(f"{common}/karo-reports/*.md"):
    if os.path.getmtime(path) >= since:
        with open(path, errors="replace") as report:
            told += "so it waits on nothing" in report.read()
added = git("log", "--no-merges", f"--since={START}", "--format=%h", "-G", "^waits-on: ", "staging", "--", "specs/open").split()
print(f"open titles with a wait read by nothing: {count}")
print(f"reports of a wait refused: {told}")
print(f"commits with a waits-on line: {len(added)}")
