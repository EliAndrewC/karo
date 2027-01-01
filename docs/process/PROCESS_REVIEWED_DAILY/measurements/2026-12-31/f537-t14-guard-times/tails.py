#!/usr/bin/env python3
# How many guards would bear a slow-tail flag at 25,000 runs a day, by three slow runs or by the seconds these lose, judged from the guards of a Stop,
# which keep every run: their share of slow runs and the seconds over the median are laid out to 25,000 runs. Run from the repository
import json, subprocess

common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
shares, runs, loses, all_ = {}, set(), set(), set()
for r in map(json.loads, open(common + "/karo-lane/step-times.jsonl")):
    if r["step"].startswith("hook:") and r["step"].endswith("-hooks") and r["judged"] >= 50 and "2026-12-24" <= r["day"] <= "2026-12-31":
        key = (r["day"], r["step"])
        all_.add(key)
        shares[key] = r["slow"] / r["judged"]
        up = 25_000 / r["judged"]
        if r["slow"] * up >= 3: runs.add(key)
        if r["slow_s"] * up >= 10: loses.add(key)
print("guard days:", len(all_), "| three slow runs:", len(runs), "| slow runs that lose 10 s:", len(loses))
for share in [0.01, 0.02, 0.05, 0.1]:
    some = {k for k, part in shares.items() if part >= share}
    print(f"slow runs of {share:.0%} or more: {len(some)}, of which losing 10 s: {len(some & loses)}, guards: {len({s for _, s in some & loses})}")
print("guards:", len({s for _, s in all_}), "| three slow runs:", len({s for _, s in runs}), "| lose 10 s:", len({s for _, s in loses}))
