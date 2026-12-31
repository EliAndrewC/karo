#!/usr/bin/env python3
# Writes the pages that step-sentence is given: for each step its name and what our own help line, hook header or `does` says of it, times struck out.
# material.py <repo> <names.txt> <out dir> <steps a page>
import json, os, re, subprocess, sys

repo, names, out, many = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
git = lambda *a: subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
TIME = re.compile(r"(?:about |some |over |under )?\b\d[\d.,]*(?: to \d[\d.,]*)?[ -]?(?:ms|s|sec|seconds?|min|minutes?|hours?)\b", re.I)

helps = {}
for f in git("ls-files", "scripts/make", "Makefile").split():
    for line in open(f"{repo}/{f}", errors="replace"):
        m = re.match(r"([a-z0-9][\w.-]*):.*?## ?(.*)", line)
        if m:
            helps[m[1]] = m[2]
does = {}
for row in json.load(open(repo + "/rust/gate/crates/checks/builder-steps.json"))["steps"]:
    for n in [*(row.get("logged") or []), row["step"].replace("make ", "make:")]:
        does.setdefault(n, row["does"])
files = git("ls-files", "rust").split()


def header(path):
    got = []
    for line in open(f"{repo}/{path}", errors="replace"):
        if not line.startswith("//"):
            break
        if "PROCESS:" not in line:
            got.append(line[2:].strip().strip("/!").strip())
    return " ".join(got)


def said(step):
    kind, rest = step.split(":", 1)
    if step in does:
        return "does: " + does[step]
    if kind == "make" and rest in helps:
        return "help: " + helps[rest]
    if kind == "hook":
        own = [f for f in files if f.endswith("/" + rest.replace("-", "_") + ".rs") and "tests" not in f]
        return "header: " + header(own[0]) if own else "the whole of our hooks at that event of Claude Code"
    if kind == "test":
        lib = [f for f in (rest + "/src/lib.rs", rest + "/src/main.rs") if f in files]
        return "the unit tests of the Rust crate at " + rest + (". Its header: " + header(lib[0]) if lib else "")
    if kind == "promotion":
        return "a check of the promotion from staging to develop. help: " + helps.get(rest, "none")
    if kind == "make":
        return "nothing of its own: look for the target in scripts/make/"
    return "nothing of its own" + ("" if kind in helps else ", and no help line for its command")


steps = [l.strip() for l in open(names)]
os.makedirs(out, exist_ok=True)
for i in range(0, len(steps), many):
    with open(f"{out}/page-{i // many + 1:02}.md", "w") as f:
        f.write("The page, whole:\n\n")
        group = ""
        for s in steps[i : i + many]:
            kind = s.split(":")[0]
            if kind != group and kind in helps:
                f.write(f"\n`make {kind}`, the command of the `{kind}:` steps: {TIME.sub('[a time]', helps[kind])[:900]}\n\n")
            group = kind
            f.write(f"- `{s}`\n  {TIME.sub('[a time]', said(s))[:900]}\n")
print(len(steps), "steps;", sum(said(s).startswith("nothing") for s in steps), "with no words of their own")
