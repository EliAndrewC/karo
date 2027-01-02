# What a finished task takes, by its kind and by its first type (S2181, 2027-01-02)

<!-- PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named -->
Asked: does any kind of task lose so much to the general opening that it needs a procedure of its own (RN-189)? Counted by `python3 by-kind.py`, this
folder's, run from the root: the lines of `karo-events/usage/usage.jsonl` in the git common directory from 2026-12-26 on that are of one task with its
minutes, joined to that task's `kind` and `type`. Minutes leave out the time between two builders. "Plan review" is the share of all those minutes that the
review, `make decide` and the rest of the review's commands took; "reviewed" is the share of tasks with a review in them at all.

| kind, or first type | tasks | minutes, median | tokens, median | turns, median | plan review | reviewed |
|---|---|---|---|---|---|---|
| local | 1206 | 16.0 | 3.3 M | 30 | 6.0% | 35% |
| mechanism | 336 | 23.0 | 6.2 M | 44 | 5.1% | 48% |
| docs | 232 | 9.5 | 2.7 M | 25 | 3.3% | 19% |
| speed | 206 | 31.9 | 7.5 M | 50 | 3.8% | 43% |
| structural | 106 | 31.1 | 9.9 M | 63 | 4.3% | 60% |
| Lane | 640 | 17.6 | 4.0 M | 32 | 4.5% | 34% |
| Check | 390 | 18.4 | 3.5 M | 32 | 4.2% | 34% |
| Measurement | 283 | 20.3 | 4.8 M | 40 | 5.5% | 39% |
| Task handling | 244 | 15.9 | 3.6 M | 29 | 4.6% | 32% |
| Hook | 215 | 23.4 | 4.3 M | 38 | 7.3% | 47% |
| Review | 98 | 15.2 | 3.2 M | 33 | 7.5% | 43% |
| Rule text | 90 | 6.4 | 2.5 M | 20 | 8.1% | 31% |
| Speed-up | 70 | 27.6 | 6.8 M | 51 | 3.2% | 43% |
| Move | 63 | 21.8 | 5.3 M | 49 | 4.8% | 59% |
| Token-efficiency | 12 | 9.4 | 2.8 M | 22 | 6.7% | 33% |

Left out of the table: the kind `measurement` and the type Map, of two tasks each, and tasks with no kind or type written.

**Read**: no kind loses over 6.0% to the plan review and no type over 8.1%, where the conversion that prompted RN-189 lost 13% (6.6 of 50.5 minutes), its hand-in
and claims triage counted in, which these shares leave out. But for structural tasks and moves, most tasks have no review at all. So no kind needs a procedure of its own to spare it the opening.

**What it does not show**: whether a written list of steps would spare a kind its other minutes, and how many follow-ups or bugs each kind leaves.
