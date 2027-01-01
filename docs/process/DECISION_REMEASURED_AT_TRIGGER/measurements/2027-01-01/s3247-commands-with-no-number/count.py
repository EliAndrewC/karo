# Counts the looks' commands that gave no number for the causes S3247 mended, and the commands it reached, since the landing (argument 1).
# A cause is told by the command's own words: a rule in `RULE=` with no decision before it, or a `make` written before the target. A
# `guard-log` command with no number counts too. TOUCHED is how many commands of looks since then hold one of those forms or the full one.
# CUT is the standing commands whose rule lacks its decision.
import glob, json, re, sys

since = sys.argv[1]
SHAPE = re.compile(r"^make |\bRULE=|^guard-log ")
BARE = re.compile(r"\bRULE=['\"]?[a-z][a-z0-9_]*(?![\w.])")
unread = touched = cut = 0
for path in glob.glob("docs/process/*/measurements/looks.jsonl"):
    for line in open(path):
        look = json.loads(line)
        if look["utc"] <= since:
            continue
        for figure in (look.get("figures") or {}).values():
            if SHAPE.search(figure.get("target") or ""):
                touched += 1
                if figure.get("value") is None:
                    unread += 1
                    print("no number:", look["task"], look["look"], figure["target"])
for path in glob.glob("docs/process/*/ident.json"):
    for trigger in json.load(open(path)).get("triggers", []):
        for figure in (trigger.get("figures") or {}).values():
            if BARE.search(figure.get("target") or ""):
                cut += 1
                print("cut:", trigger["task"], figure["target"])
print("UNREAD", unread)
print("CUT", cut)
print("TOUCHED", touched)
