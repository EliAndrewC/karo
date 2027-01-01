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

## A commit that took lines from many files is blamed by 60 of them (2027-01-01, S3680, `origins_backfilled`)

- **Weighed**: a further attempt after 529 T14, not enough because a case was left: a sweep over thousands of files was blamed file by file, and a catch-up of 4.4 days was not done in 107 minutes.
  **The cause**: two commits of the move F532.T40 took lines from 26,401 of the 45,481 files that the 3,291 commits since 2026-12-28 did, and one file's `git blame -C` takes up to 16 processor seconds.
- **Taken**: `FILES` in `blame.rs`, a GUESS: 60 files of a commit, spread evenly over all; 36 of the 3,291 commits have more. The record says how many were left, `files_not_read`. The two
  blames then took 96 and 162 s at a load of 40.
- **Rejected**: blame without `-C`: quicker on every file tried, and in several it lays a line to another commit than the full search does.
- **Rejected**: asking the reader first whether the change mends a bug: a second read for every mend, and a sweep that does mend one would still run for hours.
- **Rejected**: a time limit on each blame: what a mend is laid to would change with the load.
- **Measurements**: `measurements/2027-01-01/s3680-sweeps/results.md`.
- **Reopens**: `make bug-origins` from the last run's day still not done in 1200 s where that day is one day back, or a mend with `files_not_read` whose bug a commit brought that is in neither `brought_by` nor `turned_down`.

## How a bug was found is read from its task, and no filing is asked it (2027-01-01, S3589, `kinds_apart`)

- **Weighed**: a field with one word at each filing of a bug, working it out from where the task was filed, and reading the tasks when someone wants the count.
  A first attempt: S1222 left it aside, and said that it could not be worked out, without a sample read.
- **Taken**: the third. Of 40 bugs drawn by chance from 211, the task's own words told who met it in 36. Answers RN-240 with `kinds_apart`.
- **Rejected**: the place of filing: 36 of the 40 were filed from the coordinator's tree, whoever met them.
- **Rejected**: the word at each filing: some 50 bugs are filed a day, nothing we decide waits on the count, and the GM wants no lasting cost at a filing
  (`origins_backfilled`).
- **Reopens**: a decision that needs this count every week, or a sample of 40 where the words do not tell in ten or more.
- **Measurements**: `measurements/2027-01-01/s3589-how-found/results.md`. Of the 36, the GM met 14, a check 8, a program of the lane 7, a reader 4, a builder 3.

## A bug that no commit brought has a grouping of its own, and the groupings are said to be those in use (2027-01-01, S3641, `kinds_apart`)

- **Weighed**: a further attempt after S1222, not enough because a case was left: every value of `origin` took a fault to have a commit or an age.
  **The cause**: `origin.rs` and `reader.txt` offered no answer for a raised standard or for parts that do not fit together (the GM, 2027-01-01).
- **Taken**: `standard`, `seam` and `other`, each with words; `make bug-origins` may answer one in place of a commit, and now reads a mend that only
  adds lines too; `make task-origins` counts them apart and lists the words of `other`.
- **Rejected**: a process that reviews the groupings: the GM asked for none.
- **Reopens**: a commit plainly at fault answered `standard` or `seam`, or `other` holding several of one kind.
