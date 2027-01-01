## What counts as a regression (2026-12-02, 471 T18)

- **Weighed**: a rule that reads the titles, a tag set at filing, or the tag with a cross-check.
- **Taken**: `regression_tagged`, `undertagging_shown` and `nothing_dropped`. The GM had asked for the ratio and warned that a metric
  can mislead and be gamed: `specs/503-top-level-tidy/rulings-2026-12-02.md`, RN-067. Answers RN-067 with `regression_tagged`.
- **Rejected**: the titles alone: 471 T15 found no rule that separates a regression from an old defect.
- **Rejected**: the tag alone: leaving it off lowers the rate.
- **Reopens**: the untagged tasks naming a commit running above the tagged ones for a week, or the unclassified past a fifth of those
  filed.

## One ratio, or the kinds apart (2026-12-05)

- **Weighed**: tasks opened against tasks closed as one ratio, against the kinds counted apart.
- **Taken**: `kinds_apart`, the kinds left for the process review to set. The GM's words are in
  `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, RN-075. Answers RN-067 with `kinds_apart`. Answers RN-075 with `kinds_apart`.
- **Reopens**: a mark at filing for an old defect found nearby or a planned task.

## Three entries of a log, or a decision (2026-12-22, 503 T42)

- **Weighed**: the entries left in `docs/process/process-decisions/part-5.md`, against a decision the count cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the process review's own metrics.
- **Measurements**: the marks the task lines carry
  - `2026-12-22T22-18-38Z`: of 9,998 task lines, 717 carry a bug fix's tag and 2 a regression's

## Which commit brought a bug, looked up afterwards (2026-12-26, 529 T14)

- **Weighed**: the filer or the mender naming the commit, against a command that finds it later with `git blame` and a small model's read.
- **Taken**: `origins_backfilled`. The GM wants no lasting cost at a filing or a mend, and the record outside source control:
  `specs/open/features/529-process-changes-learn/request/01-2026-12-26-the-day-s-work-and-the-bug-index.md`.
- **Rejected**: more weight on `regression_tagged`: a filer seldom knows the commit, and 2 of 9,998 task lines carried the tag on 2026-12-22.
- **Rejected**: the tasks filed as a bug's mend alone: the tag is often left off, and some mends belong to no task.
- **Reopens**: the GM settling who reads the record, or a sample read by hand where fewer than half the named commits hold.

## Every task says where it comes from, and one report counts what follows the tasks we finish (2027-01-01, S1222, `kinds_apart`)

- **Weighed**: a further attempt after 471 T18, not enough because nothing enforced the rule: 22 task files held `regresses` beside 822 bugs'.
  And after the entry of 2026-12-05, not enough because a case was left: an old fault, new work and a half-done task had no mark and no
  report. **The cause**: the filer knows where a task comes from and was never asked.
- **Taken**: the field `origin`, worked out from a cause that is given and asked in one word otherwise, and `make task-origins`, which judges each
  finished task at the same age, 7 days and an early look at 2. Answers RN-246 with `kinds_apart`.
- **Rejected**: `new` written where the filer says nothing: 331 of 409 tasks filed as no bug name another task, so new work cannot be told from a
  half left.
- **Rejected**: judging at 2 days alone: of 48 mends whose cause is known, 23 were filed within 2 days of it and 29 within 7.
- **Rejected**: asking how a fault was found beside it: a question with a cost of its own, S3589.
- **Taken**: of the notes that waited for this (S3630): Answers RN-076 with `kinds_apart`. Answers RN-110 with `kinds_apart`.
  Answers RN-129 with `kinds_apart`. Answers RN-240 with `regression_tagged`, in part: how a fault was found is S3589's.
- **Reopens**: over a fifth of a week's filings `unknown` or not told, or another origin that the four do not hold.

## The card says what a landing red is, and the bar (2027-01-01, S3649, `kinds_apart`)

- **Weighed**: a further attempt after S1222, not enough because a case was left: the card was silent on a lint red, which the GM named as a thing apart, and on the bar. **The cause**: the
  mark of each note named the rule for its main ask, and nobody held the rest against it.
- **Taken**: both said on the card, as they were so already: a repair of a batch is no task in `make task-origins`, `make task-add` refuses a trivial title, and that report prints the bar.
  Answers RN-075 with `kinds_apart`. Answers RN-110 with `kinds_apart`. Answers RN-246 with `kinds_apart`.
- **Rejected**: a fifth origin for a lint red: it would count what is no task.
- **Rejected**: the kinds set anew by the daily review: the four are the GM's own of 2026-12-23 (RN-246). They are gone over every 30 days instead.
- **Reopens**: a lint or format red that became a task of its own and was counted as a follow-up.
