# 538-coverage-overhaul - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2027-01-01 -->
### D1 One reading of the feature's phase holds the pieces and ends the trials (T01; FR-001, FR-010, FR-011, FR-013)

`shape.md` is already the record of a feature's phase, and a task's `shape` field already names the phase it belongs to. Both are used; no new file, command or setting is made.

- **The hold.** A task whose field says `Overhaul, rollout` waits while its feature is in an earlier phase, unless `shape.md`'s line `**Trial**: <task>` names it. The line holds one task, so trials go one at a time.
  It is read where a `(waits: ...)` clause is: the ranking passes the task over, and `make builder-brief` refuses it before a tree is taken, whatever `SCHED_OK` says.
  This widens `BUILDER_SCHEDULING_POLICY.wait_never_passed`.
- **The gate.** `make feature-shape GATE=1` refuses to end the trials while the last line of the trials' table took more than twice its expected minutes (GUESS), has no expected minutes, or names a cause whose
  task is still open. It says which. This is for every overhaul.
- **The go.** Where `shape.md` has the line `**The GM's go**:`, the gate also refuses while it holds no quoted words and date. 538 has the line from the start. Other overhauls have it only where the GM asks, so
  `QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout` keeps its rule on when their yes is asked, and gains the gate's.
- **The bound**: a program cannot tell the GM's words from invented ones. It makes the session write them down, dated, where the GM and a reviewer can read them.
- **Turned down**: `make pool-hold ON=` with a new condition. `CLEAR=1` lifts such a hold, and so does a tree taken for the task, which is how pieces can go out by mistake.
- **Other readers of the phase**: `make task-add` (writes the field) and the closing check stay as they are.

<!-- plan-archive: archived 2027-01-01 -->
### D5 The page is where a builder of a red validation already looks (T02; FR-015 to FR-017)

`docs/process/filling-coverage.md` takes over the general part of the pieces' "How to run it", and the paragraph `COVERAGE GAPS` of `docs/instructions/builder/fixup.md`, which then points to it. The pieces name the page in
place of their own copy, so that a trial's mend is made once. F534's plan names it in the row on handling a failure. No common instruction for builders mentions it.

