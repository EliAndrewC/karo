# Which case of the start at `staging` costs most without need, and can it be narrowed? (S2226)

2026-12-29. **Answer**: a line that names a task costs most, needed or not: 93 of its 190 compile minutes went to starts whose change would have gone
onto `develop` as well. But nothing the line says at the start tells those from the needed: the best narrower readings save 16 minutes in 40.5
hours, about 9 a day, and send 10 to 13 tasks that needed `staging` to `develop`. `staging_start` stays as it is.

## The cases, 2026-12-28T02:21Z to 2026-12-29T18:50Z

166 starts, 272 minutes compiling libraries that `staging` had and `develop` not yet.

| case | starts | min | needed `staging` | min | not needed | min | not handed in | min |
|---|---|---|---|---|---|---|---|---|
| its line names a task | 98 | 190.0 | 48 | 97.3 | 42 | 92.6 | 8 | 0.0 |
| among the first of the priority, `develop` lacking its line | 43 | 57.5 | 7 | 17.6 | 33 | 39.9 | 3 | 0.0 |
| `[blocking]` | 14 | 22.7 | 2 | 0.1 | 10 | 12.7 | 2 | 9.9 |
| its own earlier hand-in | 4 | 1.5 | 1 | 0.1 | 3 | 1.4 | 0 | 0.0 |
| names a commit | 7 | 0.2 | 2 | 0.2 | 5 | 0.0 | 0 | 0.0 |

Needed: the task's next hand-in, laid on `develop`'s tip of its start, conflicts in code where it does not on `staging`'s. A conflict in generated
lists alone (7 starts, 24.4 min) is counted as not needed.

## Narrower readings of a line that names a task

| start at `staging` only where | starts kept | min | needed, now at `develop` | min | needless dropped | min |
|---|---|---|---|---|---|---|
| as now | 98 | 190.0 | 0 | 0.0 | 0 | 0.0 |
| the hand-in named changed code | 93 | 172.9 | 2 | 14.0 | 3 | 3.0 |
| the line names a file it changed | 66 | 122.7 | 13 | 51.0 | 19 | 16.2 |
| the line names a crate it changed | 70 | 135.0 | 11 | 48.8 | 17 | 6.2 |
| the line names any file `staging` is ahead in | 70 | 162.0 | 10 | 12.1 | 18 | 15.9 |
| the line names any crate `staging` is ahead in | 76 | 174.7 | 8 | 9.1 | 14 | 6.2 |
| the task's `waits-on` names it | 20 | 12.7 | 37 | 87.3 | 41 | 90.0 |

A `waits-on` in the task's file keeps the start in every row. The minutes of the needed are no saving: such a task meets the conflict at its hand-in, is
moved onto `staging`, and compiles there. A line mostly names a task for where it was found or measured, and the next work in the same files is
often filed so: S2370 names S2345 only as the source of a figure, and its change does not go onto a `develop` without S2345's.

The first of the priority is second. 35 of its 43 also name work that `staging` alone held, so most would start there without it, and the tree has
to hold the task's line.

## How it was got

In this folder, `/diagram/.git` holding the builds and reflogs of the window, `/karo/.git` the hand-ins (the repository moved at its end):
`python3 starts_by_why.py /diagram/.git /karo/.git 2026-12-28T02:21:00Z 2026-12-29T18:50:00Z <rows.json>`, which takes 8 minutes; `python3 narrow.py
/diagram/.git /karo/.git <rows.json>`; `python3 clash.py /diagram/.git /karo/.git <rows.json>.narrow`; `python3 first.py /diagram/.git /karo/.git
<rows.json>`.

**Not sure**: a change that goes onto `develop` cleanly may still not build or work there, so the needed are if anything too few. What one conflict
costs a builder was not timed. Starts are counted, so a task started twice counts twice.
