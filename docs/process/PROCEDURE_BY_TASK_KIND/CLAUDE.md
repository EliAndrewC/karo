A kind of task whose steps are known runs its own written procedure in place of the general plan review and close

- `own_procedure_named`: `[procedure: <name>]` on a task's line sends its builder to `docs/process/procedures/<name>.md`: an Opening check,
  a Working checklist, each step with its pitfall, and a Close-out, in that order. A line with no tag runs the default: the plan section,
  `make decide` and the plan review. A name with no file is refused at the filing and the brief, but for four that run the default.
- `close_out_replaces_review`: a procedure takes the plan review's place only where its Opening check says `replaces: plan review` and its
  Close-out names `make procedure-close`. `make quick` and the brief refuse a file that does not say whether it does, lacks a
  part or a step, or replaces the review and names no such command. No procedure file stands now, and no command writes that record: the
  first procedure to replace the review brings its own (S3515).
- `one_procedure_a_brief`: `make builder-brief` refuses tasks of different procedures together, and the brief refuses
  any kind but `fix` for a task whose procedure replaces the plan review.
- `opening_check_first`: `make builder-brief` reads the tag and the file, and refuses a fault of either before a pool tree is taken. The
  steps of the Opening check are the builder's first.

No escape. Instead: mend what the refusal names, or file the task again without the tag, or split it, and the default runs.
