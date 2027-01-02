# Counts apart from `make week-usage` what builders on an API key spent from a moment to another, and lays it beside what the hours' lines keep.
# look.py <since> [<until>]. Prints MILLIONS <weighted tokens> LOST <launches with no transcript>, then KEPT <millions the lines of those whole
# hours hold> APART <percent they stand from the same hours read here>; PRICES are those of `usage_log/list_prices.rs` on 2027-01-02.
import glob, json, os, re, subprocess, sys
from datetime import datetime, timezone

PRICES = {"opus": [4, 5, 8, 0.2, 20], "sonnet": [2, 2.5, 4, 0.1, 10], "haiku": [0.1, 0.125, 0.2, 0.01, 0.5], "fable": [8, 10, 16, 0.2, 40]}
NAMES = ["fresh", "write_5m", "write_1h", "cache_read", "output"]


def epoch(text):
    return datetime.fromisoformat(text[:19] + "+00:00").timestamp()


def weigh(model, counts):
    each = next(p for k, p in PRICES.items() if k in model)
    return sum(n * p for n, p in zip(counts, each)) / 4e6


def rows(path):
    for line in open(path, errors="replace"):
        try:
            yield json.loads(line)
        except ValueError:
            pass


def first(path):
    return next((epoch(r["timestamp"]) for r in rows(path) if r.get("timestamp")), 0)


since = epoch(sys.argv[1])
until = epoch(sys.argv[2]) if len(sys.argv) > 2 else datetime.now(timezone.utc).timestamp()
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
launches = list(rows(common + "/karo-lane/agents/launched.jsonl"))
begun, lost, seen = {}, [], {}
for one in launches:
    at = epoch(one["utc"])
    if "account" not in one or not since - 86400 <= at < until:
        continue
    folder = os.path.expanduser("~/.claude/projects/") + re.sub("[/.]", "-", one["tree"])
    if "session" in one:
        path, start = f"{folder}/{one['session']}.jsonl", at
        path = path if os.path.exists(path) else None
    else:
        for p in glob.glob(glob.escape(folder) + "/*.jsonl"):
            begun.setdefault(p, None) or begun.update({p: first(p)})
        near = [(t, p) for p, t in begun.items() if os.path.dirname(p) == folder and at <= t <= at + 600]
        path, start = (min(near)[1] if near else None), 0
    if not path:
        if at >= since - 10800:
            lost.append(one["utc"])
        continue
    session = os.path.basename(path)[:-6]
    end = min((epoch(o["utc"]) for o in launches if o.get("session") == session and epoch(o["utc"]) > at), default=until)
    for file in [path] + glob.glob(glob.escape(path[:-6]) + "/subagents/*.jsonl"):
        for r in rows(file):
            m, usage = r.get("message") or {}, (r.get("message") or {}).get("usage")
            if r.get("type") != "assistant" or not usage or m.get("model") == "<synthetic>":
                continue
            t = epoch(r["timestamp"])
            hour = usage.get("cache_creation", {}).get("ephemeral_1h_input_tokens", 0)
            counts = [usage.get("input_tokens", 0), usage.get("cache_creation_input_tokens", 0) - hour, hour, usage.get("cache_read_input_tokens", 0), usage.get("output_tokens", 0)]
            old = seen.get(m["id"])
            # an answer is written as several rows: at its first one's time, each count its largest
            if old or start <= t < end:
                seen[m["id"]] = (min(t, old[0]), m["model"], list(map(max, old[2], counts))) if old else (t, m["model"], counts)
spent = [(t, weigh(model, counts)) for t, model, counts in seen.values() if since <= t < until]
print(f"MILLIONS {sum(w for _, w in spent):.2f} LOST {len(lost)}", *lost)
kept = {}
for r in rows(common + "/karo-events/usage/usage.jsonl"):
    if "hour" in r and since <= epoch(r["hour"]) and epoch(r["utc"]) <= until:
        kept[epoch(r["hour"])] = r.get("on_a_key")
kept = {h: own for h, own in kept.items() if own}
ours = sum(w for t, w in spent if t // 3600 * 3600 in kept)
held = sum(weigh(m, [n[k] for k in NAMES]) for own in kept.values() for m, n in own["models"].items())
print(f"KEPT {held:.2f} in {len(kept)} hours APART {abs(held - ours) / max(held, ours, 1e-9) * 100:.1f}")
