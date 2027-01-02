# The daily checklist for bugs filed against bugs fixed

Load this file when: you are the `process-review` agent and your prompt names the checklist `bugs`, or you change one of its questions.

Written on 2027-01-01 (F537.T25) from the GM's words of 2026-12-31: "do we end up filing new bugs faster than we can close them" and "how many new bugs get filed for every 10 bugs fixed". The GM has not gone through it. No task carries it.
Every bar here is a GUESS, but for one: of follow-ups for every ten tasks, one is very good and near ten is trouble (RN-246). Answers RN-246.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.bugs_against_fixes -->

The report is the text of `make task-origins`. How an answer is written: `.claude/agents/process-review.md`. It has no numbered lines. Read it to its end.

Its first table has four columns: the last day, the last 3 days, the last 7, and the 7 before those. Judge by the last two; one day is too few. Filing many tasks is fine: the part `all tasks, for information` is never by itself a reason for `WRONG`.

A bug that no commit brought has rows of its own (a standard raised, parts that do not fit together, of no grouping here): it is not a fault a
change brought in, and B2 to B4 do not count it as one. These are the groupings in use now, which may be split, joined or renamed: where a better
one would help, say so. So far as we know, a commit is rightly named where a task plainly brought the fault in and did not catch it, and not for
emergent behavior or a thing nobody had thought of as a bug before.

<!-- PROCESS: FILE_LINE_CAP.place_is_a_setting -->
A source file past the 1,000-line bar is no bug while `make tiers` shows `line-bar-at` at `validation`: file none for it, whatever list you answer. The report
leaves out those already filed and says how many.

Then answer these four, each with its two figures.

- **B1. Does the pile of open bugs grow?** The line `open bugs:` has done the sum, and the table under it says which kinds grew.
  - `WRONG` where the pile grew by a tenth or more in the seven days, or in the three: name the kind that grew it most, and by how many. From the lines by day, say whether it still grows or one day made it.
- **B2. How many new bugs for every ten fixed?** The line `new bugs, for every ten judged`, read twice: under `what came of the bugs fixed, at 2 days` in the column `7 days`, the early look,
  and under `at 7 days` in the column `7 before`, the full one. No task finished this week is seven days old, so that table has nothing under `7 days`.
  - `UNTOLD` where both have fewer than ten judged, or where of all tasks filed in the last 7 days over a fifth are `not told`: the figure is then too low, by how much nobody knows. Say the figure all the same.
  - `WRONG` where either is 5 or more with ten judged. Name beside it `bugs filed for every ten fixed`, which counts old faults too.
- **B3. Did some fixes bring several?** The list `finished tasks that brought several`, its lines marked `a bug's fix`.
  - `WRONG` where one fix brought three or more, or three fixes brought two each: name them and what they brought.
- **B4. Is a fall only less filed?** Ask it where the bugs filed, or those open, fell against the 7 days before; else `FINE nothing fell`.
  - `WRONG` where new bugs for every ten tasks finished, of any kind, at 2 days, did not fall with them from `7 before` to `7 days`: then less was worked on or less was filed, and our work got no better. Where that figure cannot be read, or `not told` grew, it is `UNTOLD`.

**Not asked here**: whether a bug was worth filing, and how long one stays open.
