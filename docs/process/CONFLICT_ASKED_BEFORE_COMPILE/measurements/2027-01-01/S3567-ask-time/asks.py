# Counts the hand-in's questions asked by make builder-checks since a time, and how many reached the limit.
import datetime, glob, json, sys

since = datetime.datetime.fromisoformat(sys.argv[1].replace("Z", "+00:00"))
runs = {}
for path in glob.glob("/karo/.git/karo-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"meets-staging"' not in line:
                continue
            try:
                e = json.loads(line)
                if e.get("step") != "meets-staging" or e.get("make") != "builder-checks":
                    continue
                at = datetime.datetime.fromisoformat(e["t0"].replace("Z", "+00:00"))
            except (ValueError, KeyError):
                continue
            if at >= since:
                runs.setdefault((e.get("clone"), e.get("run")), []).append((at, e.get("code")))
# a run with CRATE= asks about the conflict first and the hand-in's questions last; a run with none asks the questions alone
asks = [sorted(r, key=lambda p: p[0])[-1] for r in runs.values()]
firsts = [sorted(r, key=lambda p: p[0])[0] for r in runs.values() if len(r) > 1]
over = sum(1 for _, code in asks if code == 124)
refused = sum(1 for _, code in firsts if code == 124)
print(f"questions asked {len(asks)}")
print(f"questions passed over per hundred {100 * over / max(len(asks), 1):.1f}")
print(f"conflict asks out of time per hundred {100 * refused / max(len(firsts), 1):.1f}")
