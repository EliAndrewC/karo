# Counts the lines of owed.txt that stand at another number, or are gone, in a later commit than the list's own.
import difflib, re, subprocess, sys
base, later, owed, crates = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
def text(c, p):
    r = subprocess.run(["git", "show", f"{c}:{p}"], capture_output=True, text=True)
    return r.stdout.split("\n") if r.returncode == 0 else None
same = moved = gone = past = 0
for row in open(owed):
    m = re.match(r"  (\S+) \(\d+\): (.*)", row)
    if not m or (crates and not any(m[1].startswith(c + "/") for c in crates)):
        continue
    a, b = text(base, m[1]), text(later, m[1])
    at = {}
    if a and b:
        for t in difflib.SequenceMatcher(None, a, b, autojunk=False).get_matching_blocks():
            at.update({t.a + i + 1: t.b + i + 1 for i in range(t.size)})
    for n in map(int, m[2].split(", ")):
        past += a is None or n > len(a)
        if n not in at: gone += 1
        elif at[n] == n: same += 1
        else: moved += 1
print(f"same number {same}, moved {moved}, changed or gone {gone}, not in the list's own commit {past}")
