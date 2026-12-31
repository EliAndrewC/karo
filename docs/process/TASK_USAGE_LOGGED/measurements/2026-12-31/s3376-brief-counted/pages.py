# counts, over the kept pages of `make ttt` made since a time, the builders told without the steps before their first word, and the accounts that do not add up
# usage: pages.py <ISO UTC> [<folder of pages>]
import datetime, pathlib, re, subprocess, sys

since = datetime.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
if len(sys.argv) > 2:
    folder = pathlib.Path(sys.argv[2])
else:
    common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
    folder = pathlib.Path(common) / "karo-ttt-pages"
pages = builders = begun = off = 0
for page in folder.glob("*-source.txt"):
    if page.stat().st_mtime < since:
        continue
    text = page.read_text()
    pages += 1
    off += re.search(r"^\* The parts come to .*not the whole$", text.split("\n## ")[0], re.M) is not None
    for task in text.split("\n## ")[1:]:
        if "What happened, in order:" in task:
            builders += max(1, len(re.findall(r"^Builder \d+, ", task, re.M)))
            begun += len(re.findall(r"^\* \*\*[^*]*: preparing the task", task, re.M))
print(f"builders told without what came before their first word: {100 * (builders - begun) / max(builders, 1):.1f}% of {builders}")
print(f"accounts that miss the whole: {off}")
print(f"pages made: {pages}")
