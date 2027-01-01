# Counts what plan reviews refused, a harm named apart from none, by type of task, and how often a task of each way of review is named as what brought a later fault
# PROCESS: PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds
# Usage: python3 -I finds.py <git common dir> <first day> <last day> [<how many refusals with a harm to print, newest first>]; run at the repository's root; it only reads.
import collections
import glob
import json
import os
import re
import sys

common, first, last = sys.argv[1:4]
show = int(sys.argv[4]) if len(sys.argv) > 4 else 0
FEATURE = re.compile(r"/(\d{3})-[^/]*/")


def field(text, name):
    found = re.search(rf"^{name}: *(.*)$", text, re.M)
    return found[1].strip() if found else ""


tasks = {}
for root in ("specs/open", "specs/closed"):
    for path in glob.glob(f"{root}/**/*.md", recursive=True):
        if re.match(r"S\d+\.md$|F\d{3}\.T\d+\.md$", os.path.basename(path)):
            tasks[os.path.basename(path)[:-3]] = (root.endswith("closed"), open(path, errors="replace").read())

runs, seen, reviewed = [], set(), set()
for path in glob.glob(f"{common}/karo-plan-reviews/*.json"):
    number = re.match(r"(\d{3})-", os.path.basename(path))
    for row in json.load(open(path)).get("block_reviews", []):
        # a review's own verdicts alone: a clear set down by make decide or the arbiter is no run
        if row.get("declared") in ("make decide", "round-arbiter"):
            continue
        heads = [re.match(r"### ([ST]\d+)\b", b) for b in row["blocks"]]
        names = {h[1] for h in heads if h}
        if not names:
            continue
        key = (path, json.dumps(row, sort_keys=True))
        if key in seen:
            continue
        seen.add(key)
        ids = {n if n[0] == "S" else f"F{number[1]}.{n}" for n in names if n[0] == "S" or number}
        reviewed.update(ids)
        if not first <= row["reviewed"] <= last:
            continue
        refused = [d for d in row["decisions"] if isinstance(d, dict) and d.get("ruling") == "NOT LEGITIMATE"]
        runs.append((row["reviewed"], sorted(ids), row["verdict"], refused))

by = collections.defaultdict(collections.Counter)
harms = []
for day, ids, verdict, refused in runs:
    kind = field(tasks[ids[0]][1], "type") if ids and ids[0] in tasks else ""
    named = [d for d in refused if str(d.get("harm") or "").strip()]
    harms += [(day, ids[0] if ids else "?", d) for d in named]
    for group in (kind or "no type told", "ALL"):
        by[group].update(runs=1, harm=int(bool(named)), none=int(bool(refused) and not named), refusals=len(refused), named=len(named))
print("type | runs | with a harm named | refused, no harm named | refusals | of them with a harm")
for group, n in sorted(by.items(), key=lambda x: -x[1]["runs"]):
    share = lambda k: f"{n[k]} ({100 * n[k] / n['runs']:.0f} in 100)"
    print(f"{group} | {n['runs']} | {share('harm')} | {share('none')} | {n['refusals']} | {n['named']}")

# what make bug-origins found to have brought each mended fault
blamed = set()
for path in glob.glob(f"{common}/karo-bug-origins/*/*.json"):
    for cause in json.load(open(path)).get("brought_by") or []:
        found = re.match(r"(?:(\d{3}) (T\d+)|(S\d+))$", cause.get("task") or "")
        if found:
            blamed.add(found[3] or f"F{found[1]}.{found[2]}")
ways = collections.defaultdict(list)
for name, (closed, text) in tasks.items():
    if closed and name in reviewed:
        ways["reviewed"].append(name)
    elif closed and re.search(r"(?:hand-in|DONE)", field(text, "verify")):
        ways["small change" if "**Small change.**" in text else "filing checklist" if "Filing checklist (in place of" in text else "other"].append(name)
print("\nclosed tasks by how they were reviewed (whatever their day), and those that make bug-origins found to have brought a later fault")
for way, names in sorted(ways.items()):
    hit = [n for n in names if n in blamed]
    print(f"{way}: {len(hit)} of {len(names)} ({100 * len(hit) / len(names):.1f} in 100)")
for day, name, d in sorted(harms, key=lambda h: h[0], reverse=True)[:show]:
    print(f"\n{day} {name} [{d['id']}] {d['summary']}\n  harm: {d['harm']}")
