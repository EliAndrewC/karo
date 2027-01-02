- Each feature holding 80 tasks or more: the ids it holds, those `specs/task-map.tsv` (gone since S1521) moved out of it, the bytes of its directory and
  the successors its spec names; by the commands in a run's commands.txt.
- The bounds: the ids are read from the files of one tree, so an id reserved, or standing on another branch alone, is not counted and
  a feature the tool calls full may show a few short of 99. The bytes are today's and not those at the last task filed, and say nothing of
  who read them. A refusal of `make task-add` is not counted, and neither is the time a successor took to claim.
- `2026-12-31/s3440-no-cap/`: whether features are still split with no cap: the successors open features name, the open tasks left in closed
  features, and the tasks held past a 99th, by `sizes.py`.
- `2026-12-31/s3456-late-tasks/`: whether a feature still hangs open for what comes much later: the open features with nothing left to work now,
  the tasks split out and those put back, and the features nine tenths done with one task open, by `late.py`.
- `2027-01-01/s3468-plan-rows/`: what a moved task leaves in its old feature's plan: the rows still under its old id, those naming an id the
  map does not give, the tasks moved, and the lines written by hand of where one went, by `rows.py`.
