# The look after a script, in the builders' trees (2026-12-31, S3447)

<!-- PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after -->
Load this file when: you weigh what the guard-file guard's look after a command costs or catches.

`look.py <since>` prints all three; run on 2026-12-31 (about 04:45Z on 2027-01-01), before the change:

| since | after-runs in builders' trees | mean seconds | minutes | hand-ins of a guard file | with no reason | refusals, builders' trees alone | refusals, another tree |
|---|---|---|---|---|---|---|---|
| 2026-12-28 | 4,900 | 0.83 | 67.5 | 528 | 1 | 23 | 30 |
| 2026-12-31 | 1,813 | 1.01 | 30.4 | 140 | 0 | 6 | 4 |

- A run is timed only where the hooks of its call took a second together, so the mean is that of slow calls and the minutes are a floor.
  They are waiting added up over all the agents at work.
- S3427 counted 29 of 51 by the tree the command stood in; these are counted by the trees of the files named. The change leaves out the 23
  and none of the 30.
- The hand-ins are matched by `HELD`, which leaves out the project's own guards, their libraries and the table of budgets.
- The one hand-in with no reason, 5456a5cae51 of 2026-12-28 (S2292), resumed after `ONTO_STAGING=1` had stopped on a conflict; S3447 mends that.
