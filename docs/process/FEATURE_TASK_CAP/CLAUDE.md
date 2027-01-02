An open feature takes any number of tasks; a closed one takes none, and a task moved keeps its old reference

- `task_cap`: there is no cap. `make task-add` files in an open feature however many tasks it holds.
- `standalone_named`: where a filing is refused under `closed_takes_none`, the refusal also prints the command that files the same words
  as a standalone task.
- `closed_takes_none`: `make task-add` refuses any task in a feature whose spec's `**Status**:` begins with Done, Superseded by or
  Withdrawn. Instead: file in the successor the refusal names, the last on the spec's `**Successors**:` line that is not closed, or, where
  that line names none, claim one (`make claim SLUG=<slug>`), have it recorded there by a spec amendment, and file there.
- `moved_only_at_close`: `make task-move` carries every open task of a feature into its successor, under new numbers, so that the
  feature can close. It is for a feature the GM asks to close, and for one with a task done whose every open task waits for something not
  soon: a time 3 days (GUESS) or more away, a kind of work on hold, or a hold on the session, a GM question or another feature. Such a one the
  session or a helper closes with `TO=standalone` and tells the GM, without asking. Not where what is left is what the feature was made
  for, or a task left can be worked now. The watchdog names each such feature once for what it has left, and `make open-features` always.
- `late_task_split_out`: a task that comes 3 days (GUESS) or more after the rest of its feature leaves it at once, by the tool. `make task-add` files it
  standalone, its text naming the feature; `make pool-hold UNTIL=` moves it out, with the tasks there that wait on it. A feature with no
  other work keeps it. Where a hold moves nothing, its reply prints the command. Instead, for what the feature was made for:
  `make task-move T=<task> F=standalone TO=<feature>` puts it back.
- `general_to_standalone`: with `TO=standalone`, `make task-move` turns the open tasks of a feature into standalone tasks: a general one, named
  `lane-builder-followups` or `task-procedures-by-kind` with or without a number after it, or one closed for what comes much later
  (`moved_only_at_close`). A task that a builder's tree or a waiting hand-in holds stays until it is let go.
- `one_task_moved`: `make task-move T=<task> F=<feature or standalone> TO=<feature or standalone>` moves one task. The feature it leaves
  closes only where that was its last open one (`FEATURE_CLOSES_WITH_REPORT.last_task_moved_away`). Its file, reviews, holds and queue place go with it, and every wait that names it, and every wait of its own, still holds. Refused, with
  nothing written: a task a builder's tree or a waiting hand-in holds, and a feature that is closed. Instead: move it once that
  work has landed, or into another feature.
- `one_successor_takes_all`: that move puts every task into one successor, the one `TO=` names or else the last open one on the
  spec's `**Successors**:` line. More than one in `TO=` is refused.
- `old_reference_followed`: a moved task's old reference goes on working. The move writes every name the task
  had in its new file's `moved-from:`, the last first, and what reads a task reference finds the file that names it; a
  task ticked while a task was a line says its old name on that line. A name that neither has is read as written, and the command that looks it up says there is no such task.

No rule has an escape.
