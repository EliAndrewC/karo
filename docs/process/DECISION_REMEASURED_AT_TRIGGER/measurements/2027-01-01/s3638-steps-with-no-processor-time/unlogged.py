"""Counts the logged steps that say no processor seconds, those that say more than the machine has, and the whole runs that say theirs (S3638).

Usage: python3 -I unlogged.py <from, UTC> [<until, UTC>] [names]
Green `Phase` lines of every event log that ended in the span, by make target and step. A step counts where it has 20 runs or more and a median of
0.05 s or more. NONE LOGGED: of those, the steps of whose runs fewer than half say `cpu`, a wait for a build slot left out, which computes nothing.
IMPOSSIBLE: runs of every step that say more seconds than all cores have in their span, a tenth of a second given for the kernel's count.
WHOLE RUNS: lines of the step `run` that say theirs. With `names`, the steps of NONE LOGGED, most runs first.
"""
import collections, datetime, glob, json, os, statistics as st, subprocess, sys

ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
words = [w for w in sys.argv[1:] if w != "names"]
since, until = ts(words[0]), ts(words[1]) if len(words) > 1 else float("inf")
root = subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/karo-events"
steps, impossible, whole = collections.defaultdict(list), 0, 0
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l:
            continue
        try:
            v = json.loads(l)
            a, b = ts(v["t0"]), ts(v["t1"])
        except (ValueError, KeyError, AttributeError):
            continue
        if v.get("ev") != "Phase" or v.get("code") or not since <= b < until:
            continue
        cpu = v.get("cpu")
        steps[(v.get("make") or v.get("src", "")) + ":" + v.get("step", "")].append((b - a, cpu is not None))
        impossible += cpu is not None and cpu > (b - a) * os.cpu_count() + 0.1
        whole += cpu is not None and v.get("step") == "run"
told = {s: r for s, r in steps.items() if len(r) >= 20 and st.median(x for x, _ in r) >= 0.05 and not s.endswith(":slot-wait")}
none = {s: r for s, r in told.items() if sum(c for _, c in r) * 2 < len(r)}
print(f"{len(told)} steps with runs enough; NONE LOGGED {len(none)} steps, IMPOSSIBLE {impossible} runs, WHOLE RUNS {whole}")
if "names" in sys.argv:
    for s, r in sorted(none.items(), key=lambda x: -len(x[1])):
        print(f"{len(r):6} {st.median(x for x, _ in r):8.2f} s  {s}")
