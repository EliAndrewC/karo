#!/usr/bin/env python3
# How many past cases the blind sizes would have caught, at 3 times the top of a size (D2's line, a GUESS): of the fault, the steps that a task named
# as far too slow with its time; of the sound ones, a step that takes just what its row of builder-steps.json says it should, a figure judged by a second reader.
# past_cases.py: run from the root of the repository
import json

TOP = {"under 0.1 s": 0.1, "some tenths": 0.7, "about 1 s": 2, "some seconds": 10, "tens of seconds": 60, "minutes": 600}
top = {r["step"]: TOP[r["size"]] for r in json.load(open(".settings/step-estimates.json"))}
SLOW = [  # task, step, the seconds its title tells
    ("S166", "make:builder-done", 62), ("S1475", "hook:escalation-hooks", 1.28), ("S1751", "builder-brief:run", 141), ("S1790", "make:builder-next", 4.2),
    ("S1956", "builder-checks:meets-staging", 4.6), ("S2308", "test:rust/gate/crates/measure_time", 64.1), ("S2374", "builder-checks:reach-pick", 9.9),
    ("S2501", "builder-checks:format", 2.0), ("S2711", "make:designate", 3.7), ("S2749", "make:split-count", 32), ("S2897", "builder-checks:check:process-idents", 4.2),
    ("S3073", "test:rust/gate/crates/lane_tier", 76), ("S3109", "make:task-time", 17),
]  # fmt: skip
missed = [(t, s, round(v / top[s], 1)) for t, s, v in SLOW if v < 3 * top[s]]
sound, stopped = 0, []
for row in json.load(open("rust/gate/crates/checks/builder-steps.json"))["steps"]:
    names = [n for n in {*(row.get("logged") or []), row["step"].replace("make ", "make:")} if n in top]
    if row.get("should") and names:  # a row's need is that of all its logged parts, so it stands beside the largest of them
        sound += 1
        most = max(top[n] for n in names)
        if row["should"] >= 3 * most:
            stopped.append((row["step"], row["should"], most))
print(f"caught {len(SLOW) - len(missed)} of {len(SLOW)}, missed: {missed}")
print(f"stopped {len(stopped)} of {sound}: {stopped}")
