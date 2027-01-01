New tasks are counted by where they came from, never as one number set against the tasks closed

- `regression_tagged`: a task for a defect that a landed change brought in names that change, `REGRESSES=<commit or task>` on
  `make task-add`. The regression rate counts those alone, per task landed in the same window.
- `undertagging_shown`: beside the rate stand the `[bugfix]` tasks that name a commit of the window and carry no such tag.
- `nothing_dropped`: a tag that cannot be read, or that names what the record cannot find, is listed as unclassified, and the rate is
  given a second time with those counted.
- `kinds_apart`: every task says where it comes from, in the field `origin` of its file: `new` work decided on, an `old` fault, one a
  `recent` task brought in, or what a task left `unfinished`, the last two naming it; and, for a bug that no commit brought, `standard <what was
  raised>`, `seam <the parts>` (parts that do not fit together, none blamed) or `other <words>`. A cause given tells it; every other filing by hand is
  asked `ORIGIN=`, and `unknown` is an answer. `make task-origins` counts by it; filed stands against finished with the origins beside, as no verdict.
  - These are the groupings in use now, not all that exists: they may be split, joined or renamed by what proves useful, and a reviewer or a filer
    who finds a better one says so; `make task-origins` lists the words of `other`. So far as we know, a commit is rightly named where a task
    plainly brought the fault in and did not catch it, and not for emergent behavior or a thing nobody had thought of as a bug before.
  - A red at a landing that is no defect, as a lint, a wording or a format, is none of these: the batch's fix-up mends it and it is no task, so no figure
    here holds it. `make task-add` refuses it as a task (`trivial.rs`).
  - The bar is the GM's: of follow-ups for every ten tasks finished, one is very good and the effort to go under it not worth it, near ten is the trouble, and
    with more than ten the work never catches up.
  - Who met a bug (a check, a reader, a builder, a program of the lane, the GM) is no field and no filing is asked it. Its task's own words tell it in
    nine of ten, so whoever wants the count reads a sample of them; where it was filed from does not tell it.
  - The groupings are gone over every 30 days, by `DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at`.
- `origins_backfilled`: which commit brought each bug that was mended is looked up afterwards, by `make bug-origins`, which catches up from
  its last run. No filing and no mend is asked for it. It is never made to name a commit: it may answer `standard`, `seam` or `other` instead. A commit that took lines from more than 60 files is read by 60 of them, spread over all, and its
  record says how many were left (`files_not_read`).

**Escape**: none; nothing here refuses a filing. The kind of change a task makes is `BUILDER_PRE_REVIEW`'s mark, another thing.
