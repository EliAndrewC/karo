`make static` runs every crate's lint, format, coverage and dead-code checks, so it is far too slow to iterate with, and tasks were
iterating with it: it was the largest `make` in the window that was timed, 30.8 minutes. A check of the crates a task changed answers the
same question while it is being worked, and one full run at the end answers it for the whole tree.

- `third_run_refused`: the limit is `STATIC_RUNS_A_TASK`, 2, a GUESS: one run to see the static checks' findings, one to confirm them fixed.
  The message names `make crate-checks CRATE="<crates>"` for the crates changed since `develop`'s merge base, uncommitted and untracked
  files included, or `make quick` where no Rust crate changed. The crates are read in the tree the `make` runs in, not the session's: a
  builder's `cd <worktree> && make static` would otherwise be shown none of its own. `STATIC_OK="<reason>"` in the command is for a closing
  run that confirms real fixes after both runs are spent: one task's first run was red on a file's length and its second on two new lints,
  each was fixed at its cause, and the round arbiter let the third stand (its ruling of
  2026-11-25 in `F449/arbiter.jsonl`, named in history.md's first entry). A run repeated blind, with nothing fixed since the last red, does
  not qualify, nor does one made while still iterating, which `make crate-checks` answers. That command runs the changed crates' lint,
  format, tests and coverage, and not the file-length check `make static` also runs; the reason is recorded, and with none the call is
  refused. `STATIC_OK` opens the count alone, not the refusal below. Where every builder's tree runs only its crates' checks, no
  builder starts a `make static`, so the limit seldom comes up; it stands for whoever does.
- `whole_task_counted`: the bound is on a task, not on an agent, so a task cannot win more runs by changing hands. The
  task is the one the call's own event-log line is filed under. With none there is nothing to count by, so the call passes and the
  guard log records it.
- `reached_runs_counted`: a call another guard refused ran nothing, and should not cost the task a run. A call naming `make static` is known to have run by its result line in the event log,
  so a chain stopped before its `make static` is counted today, a fault of the code, not the rule.
  A run still going in another session's foreground has no result line and is not counted yet. A failed run counts.
- `count_from_landing`: a refused landing resets nothing. A task that never landed counts from its first `make task-start`, and with none
  from the log's beginning. A later start or a `make task-unstart` resets nothing: the count is of runs since
  the task's work last went out, and neither sends anything out.
- `foreground_closing_refused`: a builder waiting on a check in the foreground is not writing its plan section, which needs no check's
  result. Refusing changes only how the run is launched. `make static` and `make hooks-test` are two of the three checks of the
  closing step; the third, `make quick`, is not refused, and why it was left out is unexplained. A builder whose tree's review tier is past `builder` writes no plan section, so it passes: a background run would only end
  its turn and wake the coordinating session for nothing. The main session is refused at every tier, since it still writes plan sections.
  `make hooks-test SUITE=<guard>` runs the one suite of the hook or script being changed: its result decides the next edit, so it is the
  edit loop and no closing check. A dry run checks nothing. A chain that also runs the whole check is refused as before.
  `FOREGROUND_OK="<reason>"` in the command is for a run whose result the very next step needs, with nothing to do beside it; with no reason
  it is refused. `STATIC_OK` does not open this rule, or a builder past its count would get a foreground run with it. A chained `make
  decide` does not cover it either.
- `closing_order_told`: the plan section, the decide and the report need no check's result, so a check started first runs while they are written. The
  notice names the check its reader runs: a builder `make builder-checks` in the foreground, since its brief leaves `make static` to the
  landing tier; the main session `make static` in the background, or, with work carried for a batch landing, the lane's own gate; and it says nothing while a
  landing the main session started since the edit runs. It reads Edit, Write and NotebookEdit lines alone, so a code edit made from the shell is missed, and why
  the shell's edits are left out is unexplained; a plan, a task list and a Markdown document are no code. There is no escape, since nothing is refused.
