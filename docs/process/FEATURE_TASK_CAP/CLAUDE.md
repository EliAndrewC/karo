An open feature takes any number of tasks; a closed one takes none, and a task moved keeps its old reference

- `task_cap`: there is no cap. `make task-add` files in an open feature however many tasks it holds.
- `standalone_named`: where a filing is refused under `closed_takes_none`, the refusal also prints the command that files the same words
  as a standalone task.
- `closed_takes_none`: `make task-add` refuses any task in a feature whose spec's `**Status**:` begins with Done, Superseded by or
  Withdrawn. Instead: file in the successor the refusal names, the last on the spec's `**Successors**:` line that is not closed, or, where
  that line names none, claim one (`make claim SLUG=<slug>`), have it recorded there by a spec amendment, and file there.
- `moved_only_at_close`: `make task-move` carries every open task of a feature into its successor, under new numbers, so that the
  feature can close. It is for a feature the GM asks to close.
- `general_to_standalone`: with `TO=standalone`, `make task-move` turns the open tasks of a general feature, one named
  `lane-builder-followups` or `task-procedures-by-kind` with or without a number after it, into standalone tasks. A
  task that a builder's tree or a waiting hand-in holds stays until it is let go.
- `one_task_moved`: `make task-move T=<task> F=<feature or standalone> TO=<feature or standalone>` moves one task. The feature it leaves
  closes only where that was its last open one (`FEATURE_CLOSES_WITH_REPORT.last_task_moved_away`). Its file, reviews, holds and queue place go with it, and every wait that names it, and every wait of its own, still holds. Refused, with
  nothing written: a task a builder's tree or a waiting hand-in holds, and a feature that is closed. Instead: move it once that
  work has landed, or into another feature.
- `one_successor_takes_all`: that move puts every task into one successor, the one `TO=` names or else the last open one on the
  spec's `**Successors**:` line. More than one in `TO=` is refused.
- `old_reference_followed`: a moved task's old reference goes on working. The move writes old and new in `specs/task-map.tsv`, and what
  reads a task reference follows it there, through as many moves as it has made.

No rule has an escape.
