# counts, over the kept pages of `make ttt` made since a time, the minutes of the waits told with no word of what they were for
# usage: unnamed.py <ISO UTC> [<folder of pages>]
import datetime, pathlib, re, subprocess, sys

since = datetime.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00")).timestamp()
if len(sys.argv) > 2:
    folder = pathlib.Path(sys.argv[2])
else:
    common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
    folder = pathlib.Path(common) / "karo-ttt-pages"
pages = unnamed = all_waits = 0
for page in folder.glob("*-source.txt"):
    if page.stat().st_mtime < since:
        continue
    pages += 1
    # a row under a step, its seconds written after its words: `  * 1 min 51 s: waiting for the checks to end111.1`
    for words, secs in re.findall(r"^ +\* [^:]*: (waiting for .*?)\W*?(\d+\.\d+)\W*$", page.read_text(), re.M):
        if "turn to compile" in words:
            continue
        all_waits += float(secs)
        unnamed += float(secs) * (words == "waiting for an earlier command to end")
print(f"waits told with no word of what they were for: {100 * unnamed / max(all_waits, 0.001):.1f}% of {all_waits / 60:.0f} min")
print(f"pages made: {pages}")
