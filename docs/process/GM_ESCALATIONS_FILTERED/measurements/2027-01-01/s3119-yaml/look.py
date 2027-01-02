# Reads the headers of a stretch's finished tasks with PyYAML and says how many `make yaml-errors` judged otherwise, by its ids.
# Usage: look.py <start utc> [<end utc>]
import datetime
import re
import subprocess
import sys

import yaml

now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
lo, hi = sys.argv[1], (sys.argv[2:] + [now])[0]


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def bad(text):
    if not text.startswith("---\n") or "\n---" not in text[3:]:
        return True
    try:
        held = yaml.load(text[4:].split("\n---", 1)[0], yaml.BaseLoader)
    except yaml.YAMLError:
        return True
    return not (isinstance(held, dict) and held.get("id") and held.get("title"))


said = subprocess.run(["make", "yaml-errors", f"SINCE={lo}", f"UNTIL={hi}"], capture_output=True, text=True).stdout
told = set(re.findall(r"^([SF]\d\S*): ", said, re.M))
work = int(re.search(r"WORK (\d+)", said)[1])
rev = git("rev-list", "-1", "--first-parent", f"--before={hi}", "develop").strip()
start = git("rev-list", "-1", "--first-parent", f"--before={lo}", "develop").strip()
name = re.compile(r"/(S\d+[a-z]?|F\d+\.T\d+[a-z]?)\.md$")


def closed(at):
    paths = git("ls-tree", "-r", "--name-only", at, "--", "specs/").split()
    return {name.search(p)[1]: p for p in paths if name.search(p) and "closed" in p.split("/")}


# the files come to the closed folder in the stretch, the withdrawn left out
was, is_now = closed(start), closed(rev)
texts = {i: git("show", f"{rev}:{p}") for i, p in is_now.items() if i not in was or i in told}
mine = {i for i, t in texts.items() if not re.search(r"^withdrawn:", t.split("\n---", 1)[0], re.M)}
wrong = {i for i in mine if bad(texts[i]) != (i in told)}
print(f"closed by the folders {len(mine)}, WORK {work}")
print(f"DIFFERS {len(wrong)} {' '.join(sorted(wrong))}")
