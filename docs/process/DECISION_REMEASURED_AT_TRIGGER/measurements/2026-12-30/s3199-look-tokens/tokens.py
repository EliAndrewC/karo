#!/usr/bin/env python3
# The tokens the looks' agents took, by UTC day: python3 -I tokens.py [FROM [TO]], times in ISO form.
# An agent of the looks is a transcript whose opening names looks-read.md, looks-day.md or the hand fixes' bundles; it is booked to the
# day of its first line. A message is counted once, by its id: input, cache written, cache read and output. `new` leaves the cache reads
# out. Beside them the misses that the looks' records on `staging` hold, by the day each was judged, a figure at each look.
# The last line is both a day, over the whole span.
import collections, datetime, glob, json, os, subprocess, sys

FROM, TO = (sys.argv[1:] + ["2026-12-26", "9999"][len(sys.argv) - 1:])[:2]
KINDS = {"looks-read.md whole": "figures", "looks-day.md whole": "day question", "Fixes made by hand": "hand fixes"}
runs, new, total, misses = (collections.Counter() for _ in range(4))
for path in glob.glob(os.path.expanduser("~/.claude/projects/*/*.jsonl")):
    with open(path, errors="replace") as f:
        head = "".join(f.readline() for _ in range(8))
        kind = next((k for words, k in KINDS.items() if words in head[:20000]), None)
        if not kind:
            continue
        f.seek(0)
        seen, day = {}, None
        for line in f:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            day = day or row.get("timestamp")
            m = row.get("message")
            if row.get("type") == "assistant" and isinstance(m, dict) and m.get("usage"):
                seen[m.get("id")] = m["usage"]
    if not day or not FROM <= day < TO:
        continue
    key = (day[:10], kind)
    runs[key] += 1
    for u in seen.values():
        fresh = sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "output_tokens"))
        new[key] += fresh
        total[key] += fresh + (u.get("cache_read_input_tokens") or 0)
rows = subprocess.run(["git", "grep", "-h", "-F", '"look"', "staging", "--", "docs/process/*/measurements/looks.jsonl"], capture_output=True, text=True).stdout
for line in rows.splitlines():
    r = json.loads(line)
    for f in r.get("figures", {}).values():
        when = f.get("read") or r["utc"]
        if f.get("stands") in ("missed", "damage", "small") and FROM <= when < TO:
            misses[when[:10]] += 1
for key in sorted(runs):
    print(f"{key[0]} {key[1]}: {runs[key]} agents, {total[key] / 1e6:.2f} M tokens, {new[key] / 1e6:.2f} M new")
for day in sorted(misses):
    print(f"{day} misses {misses[day]}")
end = datetime.datetime.now(datetime.timezone.utc) if TO == "9999" else datetime.datetime.fromisoformat(TO).replace(tzinfo=datetime.timezone.utc)
gone = (end - datetime.datetime.fromisoformat(FROM).replace(tzinfo=datetime.timezone.utc)).total_seconds() / 86400
spent = sum(n for (_, kind), n in total.items() if kind == "figures") / 1e6
print(f"A DAY {spent / gone:.1f} M tokens of the figures' agents, MISSES {sum(misses.values()) / gone:.1f}")
