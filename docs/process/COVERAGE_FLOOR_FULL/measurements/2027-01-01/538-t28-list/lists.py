# Counts the coverage lists the briefs wrote since ARGS={start}, and those among them that hold no entry under a function.
import datetime, pathlib, subprocess, sys

since = sys.argv[1] if len(sys.argv) > 1 else "0"
if not since.replace(".", "").isdigit():
    since = str(datetime.datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp())
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
lists = [p for p in pathlib.Path(common, "karo-coverage").glob("*.md") if p.stat().st_mtime >= float(since)]
print(f"lists written: {len(lists)}")
print(f"lists without an entry: {sum(1 for p in lists if '  ~ in ' not in p.read_text())}")
