Each builder's own plan review is judged on four figures against the week before it, and each task on its kind of work

- `five_figures`: the review is judged by `make pre-review-figures UNTIL=<the day it is read> HOURS=<48 or 168> N=60
  START=2026-12-09T14:48:38Z OUT=<dir>`, a change, a builder or a task counting only where every task it names was first
  briefed at or after `START`: (1) follow-up tasks filed a landed change, (3) changes reaching
  main an hour, (4) a task's builder wall minutes and (5) tokens, against the baseline (measurements.jsonl line 1). Figure (2) counted the
  findings of a review that is gone.
- `kind_tagged`: `make task-add` refuses a box carrying neither `KIND=<kind>/<domain>` nor a `[kind: <kind>/<domain>]` in its
  title (`structural`, `mechanism`, `local`, `speed` or `docs`; `tooling` or `map`) and writes `[kind: <kind>/<domain>]` on
  its line; a `FOLD_INTO=` note is asked none, and a box written otherwise is unchecked, its
  change `untagged`.
- `follow_ups_by_kind`: figure (1) is read by kind too, each follow-up under the kind of the change that shook it out
  (`untagged` where its tasks carry none), each kind's mean beside its expected rate: 1.5, 0.8, 0.1, 0.4 and 0.1 (GUESSes).

**Escape**: none. `kind_tagged` alone refuses; the rest are a measure.
