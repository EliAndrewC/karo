#!/usr/bin/env python3
# Checks the sentences on what each step accomplishes, and writes the prompts that step-estimate is given.
# prompts.py <repo> <git common dir> <names.txt> <sentences.tsv> <out dir> <steps a prompt>
# It writes no prompt while a sentence is missing, holds a time or a word of how, or names a step that was not asked.
import glob, os, re, subprocess, sys

repo, common, names, sentences, out, many = *sys.argv[1:6], int(sys.argv[6])
git = lambda *a: subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
steps = [l.strip() for l in open(names)]
says = dict(l.rstrip("\n").split("\t", 1) for l in open(sentences))

# a duration, a word on speed, or a word of how; read by hand after this, since no list of words holds every way to say how
BAD = re.compile(
    r"\b\d[\d.,]*[ -]?(?:ms|s|secs?|seconds?|mins?|minutes?|hours?)\b|\b(?:slow|slower|fast|faster|quick|quickly|cheap|cheaply|expensive|long-running|cached?|caches|index(?:ed)?|in parallel|"
    r"subprocess|thread|cargo|clippy|rustc|awk|grep|jq|shell(?:s|ed)? out|spawns?|re-?uses?|re-?used|incremental(?:ly)?|sccache|UNKNOWN)\b",
    re.I,
)
faults = [f"{s}: no sentence" for s in steps if s not in says] + [f"{s}: not asked" for s in says if s not in steps]
faults += [f"{s}: '{m[0]}' in: {t}" for s, t in sorted(says.items()) for m in [BAD.search(t.replace(s, ""))] if m]
if faults:
    sys.exit("\n".join(faults))

files = git("ls-files").split("\n")
rs = [f for f in files if f.endswith(".rs")]
text = {f: open(f"{repo}/{f}", errors="replace").read() for f in rs}
tomls = [os.path.dirname(f) for f in files if f.endswith("/Cargo.toml")]
owner = lambda f: max((c for c in tomls if f.startswith(c + "/")), key=len, default="")
size = {}
for f, t in text.items():
    a = size.setdefault(owner(f), [0, 0])
    a[0] += t.count("\n")
    a[1] += len(re.findall(r"#\[test\]", t))
mb = lambda pattern: sum(os.path.getsize(p) for p in glob.glob(common + pattern)) / 1e6
lines = lambda path: sum(1 for _ in open(common + path, "rb"))
mem = int(re.search(r"MemTotal:\s+(\d+)", open("/proc/meminfo").read())[1]) / 1e6
counts = f"""# The project's counts

- {len(files) - 1} files kept in git, {sum(os.path.getsize(f'{repo}/{f}') for f in files if f and os.path.isfile(f'{repo}/{f}')) / 1e6:.0f} MB; {git('rev-list', '--count', 'HEAD').strip()} commits.
- {len(tomls)} Rust crates, {len(rs)} Rust files, {sum(a[0] for a in size.values())} lines, {sum(a[1] for a in size.values())} tests. An ordinary task changes one or two crates and some hundred lines.
- {sum(f.startswith('specs/') and '/tasks/' in f or 'standalone-tasks/' in f for f in files)} task files, {len({f.split('/')[2] for f in files if f.startswith('docs/process/') and f.count('/') > 2})} process decisions with a folder each, {sum(f.startswith('scripts/') for f in files)} files of scripts.
- The event log: {mb('/karo-events/*.jsonl'):.0f} MB in {len(glob.glob(common + '/karo-events/*.jsonl'))} files. The lane's log: {mb('/karo-lane/lane.jsonl'):.0f} MB, {lines('/karo-lane/lane.jsonl')} lines. Both only grow at their end.
- The machine: {os.cpu_count()} processor cores, {mem:.0f} GB of memory, a solid-state drive. Up to some twenty tasks are worked on side by side in trees of their own.
"""
page = open(repo + "/docs/process/question-lists/expected-times.md").read()
os.makedirs(out, exist_ok=True)
for i in range(0, len(steps), many):
    some = steps[i : i + many]
    tests = [s for s in some if s.startswith("test:")]
    sizes = "".join(f"- `{s[5:]}`: {size.get(s[5:], [0, 0])[0]} lines, {size.get(s[5:], [0, 0])[1]} tests\n" for s in tests)
    with open(f"{out}/prompt-{i // many + 1:02}.md", "w") as f:
        f.write(f"{page}\n{counts}\n")
        if tests:
            f.write(f"The crates whose tests are asked about, their tests counted with their other lines:\n\n{sizes}\n")
        f.write("# The steps\n\n" + "".join(f"- `{s}`: {says[s]}\n" for s in some))
print(len(steps), "steps in", -(-len(steps) // many), "prompts")
