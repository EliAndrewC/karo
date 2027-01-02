# counts the small changes landed since a time that give a guard a refusal, and those whose section holds no Guard line
import re
import subprocess
import sys


def git(*words):
    return subprocess.run(["git", *words], capture_output=True, text=True, errors="replace").stdout


LIST = re.compile(r'\[\s*(?:"[^"\n]*"|&?\w+)(?:\s*,\s*(?:"[^"\n]*"|&?\w+))*\s*,?\s*\]')
WORD = re.compile(r'"([A-Za-z_]+(?:-[A-Za-z_]+)+)"')


def code(text):
    text = re.split(r"\n#\[cfg\(test\)\]\nmod \w+ \{", text)[0]
    return "\n".join(l for l in text.splitlines() if not l.strip().startswith("//"))


def entries(text, event):
    """The rule argument of each log entry of the event, as written."""
    for m in re.finditer(rf'"{event}",', text):
        args, depth, quoted = [""], 0, False
        for c in text[m.end():m.end() + 2000]:
            quoted ^= c == '"'
            if not quoted:
                depth += (c in "([{") - (c in ")]}")
                if depth < 0:
                    break
                if c == "," and depth == 0:
                    args.append("")
                    continue
            args[-1] += c
        args = [a.strip() for a in args if a.strip()]
        if args:
            yield args[min(1, len(args) - 1)]


def named(rule):
    found = re.match(r'"([^"\s]+)"', rule)
    return found and found[1]


since = sys.argv[1]
small = refusing = unanswered = answered = nothing_new = 0
for commit in git("log", "--no-merges", f"--since={since}", "--format=%H", "--", "rust/guard/**/guards/**").split():
    added = [l[1:] for l in git("show", "--format=", "-U0", commit, "--", "specs").splitlines() if l.startswith("+")]
    if not any(l.startswith("**Small change.**") for l in added):
        continue
    small += 1
    lines = [l for l in added if l.startswith("**Guard.**")]
    answered += bool(lines)
    nothing_new += any(re.search(r"(?i)no (?:new )?refusal|renamed", l) for l in lines)
    was, now = set(), set()
    for path in git("diff-tree", "--no-commit-id", "--name-only", "-r", "--no-renames", commit, "--", "rust/guard").split():
        if "/guards/" not in path or re.search(r"tests?(/|\.rs)|_tests", path):
            continue
        was |= set(re.findall(r'"([^"\s]+)"', code(git("show", f"{commit}^:{path}"))))
        text = code(git("show", f"{commit}:{path}"))
        now |= {named(r) for r in entries(text, "blocked") if named(r)}
        guard = re.match(r"(.*/guards/[^/]+?)(?:\.rs$|/)", path)[1]
        files = git("ls-tree", "-r", "--name-only", commit, guard + ".rs", guard + "/").split()
        if any(not named(r) for f in files for r in entries(code(git("show", f"{commit}:{f}")), "blocked")):
            passed = {named(r) for e in ("escaped", "passed", "permitted", "rewrote", "reminded") for r in entries(text, e)}
            now |= set(WORD.findall(LIST.sub("[]", text))) - passed
    if now - was:
        refusing += 1
        if not lines:
            unanswered += 1
            print(commit[:10], sorted(now - was))
print(f"small changes to a guard: {small}")
print(f"of them naming a new refusal: {refusing}")
print(f"of them with no Guard line: {unanswered}")
print(f"small changes with a Guard line: {answered}")
print(f"Guard lines that say nothing is new: {nothing_new}")
