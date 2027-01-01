# steps.py <trace>: the git starts of a trace (trace.py) by the step of the lane that asks, and how many gave the last answer again. A step
# is told by the functions above the start, of which the trace holds fourteen; a test's own are those with none of them.
import collections, contextlib, io, os, runpy, sys

with contextlib.redirect_stdout(io.StringIO()):
    read = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "repeats.py"))
rows, words, kind = read["rows"], read["words"], read["kind"]
STEPS = [
    ("a filing", ["land_filing::", "lane_dispatch::filing", "task_add::"]),
    ("a hand-in", ["land_hand_in::", "builder_done", "task_tick::"]),
    ("a promotion", ["lane_snapshot::", "lane_batch::", "lane_tier::", "land_run::"]),
    ("a brief and the builders' trees", ["task_brief::", "task_tree::", "lane_dispatch::"]),
    ("the queue and the watch", ["karo_queue::", "lane_watch::", "karo_gate_lane::"]),
    ("a carry or an ejection", ["land_carry::"]),
]


def step(callers):
    return next((name for name, marks in STEPS if any(m in callers for m in marks)), "a test's own, or not told")


starts, acts, again, last, asker = (collections.Counter() for _ in range(5))
for row in sorted(rows, key=lambda r: int(r[1])):
    where, said = words(row)
    key = (row[2], where, tuple(said), row[6])
    if row[0] == "S":
        asker[key] = step(row[9])
        starts[asker[key]] += 1
        acts[asker[key]] += kind(said).startswith("a step")
    elif not kind(said).startswith("a step"):
        again[asker[key]] += last[key + (row[5],)] == row[7]
        last[key + (row[5],)] = row[7]
for name, n in starts.most_common():
    print(f"{n:6} starts {acts[name]:5} change the repository {again[name]:5} repeats {n - again[name]:6} needed  {name}")
