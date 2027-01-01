## The daily run judges how long tasks and promotions take, and the four-hourly look no longer does (2027-01-01, F537.T06, `one_judge_a_figure`)

- **Weighed**: a first attempt at two judges of one figure; F537.T04 wrote the rule and left the look as it was. **The cause**: this run was added beside the look, whose page still named the same minutes.
- **Taken**: the reports on tasks and on promotions end with `make pace ... JUDGE=`, which prints each figure moved here with its limit. A command of a report with no `{TEXT}` adds to the report; one with it takes the place of the line that named the page.
- **Taken**: the run's own makes are told no `KEEP`: make puts the runner's `KEEP=1` in the environment, and `make pace` would have run as the look that is kept, refused `JUDGE=` and lost both reports.
- **Taken**: questions T8 and P6 ask of those figures, and T5 also of a call with no make goal from two minutes on (a GUESS).
- **Rejected**: the moved figures asked in both places for a while: it is the double asking this takes away.
- **Measurements**: `docs/process/TARGET_TIME_RATCHETED/measurements/2027-01-01/537-t06-one-judge/results.md`.
- **Reopens**: a daily report skipped because `make pace JUDGE=` failed, or a slow-down of the moved figures that stood over 48 hours unseen.

## The daily checklist asks what held all the work up most (2027-01-01, S3621, `checklist_read_cheaply`)

- **Weighed**: a further attempt after F537.T04, not enough because a question was missing: its questions are of steps and of single tasks. RN-023 asks for "whatever the current bottleneck in the system is" and whether it
  "is unavoidable". **The cause**: a step that takes what it should, or a place for a builder that stands empty, is slow by no estimate.
- **Taken**: question T9 of `review-tasks.md`, by the part of `make ttt` that says where the builders' time went, and a few words to the reader of causes on whether it could have been avoided. Over a tenth of the minutes is a GUESS.
  Answers RN-023 with `checklist_read_cheaply`. Answers RN-005 with `checklist_read_cheaply`. Answers RN-042 with `checklist_read_cheaply`. Answers RN-192 with `checklist_read_cheaply`.
- **Taken**: `FINE` where the GM or the week's limit stopped the work, or it would be wrong on each such day.
- **Rejected**: a report of its own: `make ttt` has the figures, and the review reads it already.
- **Rejected**: that T9 leads the findings: S3633 puts right which findings the reader of causes is asked of.
- **Measurements**: `../REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3621-ten-notes/results.md`: `WRONG` on the report of 2026-12-31 (40 in 100 of the minutes, and no question named it), `FINE` on the next.
- **Taken**: of the notes judged again (S3625): Answers RN-074 with `checklist_read_cheaply`. Answers RN-195 with `checklist_read_cheaply`.
  Answers RN-250 with `checklist_read_cheaply`. Answers RN-239 with `short_changes_asked`.
- **Reopens**: T9 called wrong three runs running with nothing owed; or the GM finds a bottleneck that a run's T9 passed.

## Each checklist's call for its figures reads only what those figures need (2027-01-01, F537.T32, `one_judge_a_figure`)

- **Weighed**: a further attempt after F537.T06, not enough because this was left by plan (its `results.md` says that the run makes the same look twice). **The cause**: `make pace JUDGE=` reused the look of a reader that asks for every figure.
- **Taken**: a part that no asked figure is read from is not read: no task for promotions, no promotion for tasks, and for neither the session's turns, its refusals or the test times. The four-hourly look reads all, as before.
- **Taken**: the tasks an hour that reached `develop` are found by the index of 534 T14, and no longer by holding each task against each commit.
- **Taken**: the 343 processor seconds it was filed on were an unoptimized build; on develop's the whole look takes 47, so the two calls took some 94 a day. Small, but the change is 50 lines.
- **Rejected**: one look for both, kept between the two calls: a kept file to make, name and clear away, for the build lines that are still read twice.
- **Measurements**: `measurements/2027-01-01/f537-t32-one-look/results.md`. The calls after the change are not timed on develop's build; its `look.py` reads them from the daily runs.
- **Reopens**: a run that takes over 130 s for its reports (a GUESS: the 57 to 67 s without these calls, and one whole look), or a checklist left without its figures.

## A promotion is in the figures of the stretch in which it was over, as a validation is (2027-01-01, F537.T31, `checklist_read_cheaply`)

- **Weighed**: a further attempt after F537.T07, not enough because a case was left: it mended this for validations and filed it for promotions. **The cause**: `promotions.rs` took a promotion by its beginning and told only those over by the end, so one over the line between two daily runs was in neither.
- **Taken**: a stretch has in its figures the promotions that were over in it, also one begun before it, told whole from its own beginning. One still under way at the end is named as in no figure, as before.
- **Taken**: the wait before a promotion is told by the stretch in which that promotion began, whole. It was lost too where the line fell in it.
- **Rejected**: cutting a promotion at the line, a part told by each: its whole time, by which it is ranked and judged, would then stand in neither.
- **Rejected**: naming one that began before and never reached `develop`: every later report would name it again. The stretch in which it began does.
- **Measurements**: `measurements/2027-01-01/f537-t31-spanning/results.md`: of the two daily runs so far, the second did not count `check-5131`.
- **Reopens**: `look.py` beside it prints a promotion in no report.

## The token limit alone bounds a daily run, and what it leaves is asked first by the next (2027-01-01, S3633, `checklist_read_cheaply`)

- **Weighed**: a further attempt after F537.T22, not enough because left by plan: it counted what nobody was asked and kept the cap of eight. **The cause**: two counts bounded a run beside its tokens, and what they cut was kept nowhere.
- **Taken**: the counts `findings` and `tasks` are gone and `tokens` is 8000000 (`.settings/process-review.json`). Causes are asked eight at a time, so that the limit can stop between askings.
- **Taken**: a finding weighs the largest share of a line it names (`filed::named`); one that names none stands as the middle one, a GUESS. No report leads the order, since `carried` heads the next run.
- **Taken**: the program tells the review's own use, and question `C5` of `review-changes.md` reads it over two weeks. A limit found too low is `PROPOSE`, told to the session.
- **Rejected**: the sum of the shares of the lines a question names: `C2` to `C4` outranked steps that lose over 3000 s a day in the run of 2027-01-01.
- **Rejected**: one agent for all findings: the limit could not stop it, and nothing would be left to carry.
- **Reopens**: a run shows `DROPPED` over 0; or askings of one cause file two tasks for it.

## The daily review catches up the causes of bugs before it asks for their count, and reads the report where that fails (2027-01-01, S3634, `bugs_against_fixes`)

- **Weighed**: a first attempt at this trouble: the report of 2027-01-01 read causes up to 2026-12-28 only. The entry of 2027-01-01 (F537.T25) rejected `make bug-origins` run by the review. **The cause**: `.settings/process-review.json` named `task-origins` alone, which counts what `bug-origins` kept.
- **Taken**: a report's `before` commands are run ahead of it by a kept run, and `bugs` names `bug-origins`. A failure is a line of what the report lacks, so F537.T25's reason against, that one failed read loses the report, no longer holds.
- **Taken**: the review gives it 1200 s (`WITHIN=`, a GUESS under the 1800 s `REVIEW_S`): a catch-up of 4.4 days was not done in 107 minutes, two slow `git blame` reads left.
- **Rejected**: no bound: the runner would call the run broken off.
- **Rejected**: `bug-origins` listed with the report's own commands: its failure would lose the report, and its words would stand in the report's text.
- **Rejected**: `task-origins` catching up itself: it is also run by hand, and would then ask a model unasked.
- **Reopens**: a first row of a run over 1500 s, `read up to` more than 2 days old, or `make bug-origins failed` on two pages running.

## The daily checklist asks whether something cheap has come to use many tokens (2027-01-01, S3655, `checklist_read_cheaply`)

- **Weighed**: a further attempt after S3621, not enough because a question was missing: it answered RN-020 by the caps on large records, and nothing looked for the next such thing. **The cause**: every question was of time.
- **Taken**: question T10 of `review-tasks.md`, tokens a turn. Answers RN-020 with `checklist_read_cheaply`. Answers RN-245 with `checklist_read_cheaply`, by T8 for the minutes of small tasks; S3681 has their other costs.
- **Rejected**: the review looking at maps (RN-001): they are a project of their own, whose list for map work asks it of each change.
- **Measurements**: `../REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3655-six-notes/results.md`: `FINE` on one report, `WRONG` on the other.
- **Reopens**: T10 called wrong three runs running with nothing owed.

## The daily checklist asks what the day's small changes cost beside their minutes (2027-01-01, S3681, `checklist_read_cheaply`)

- **Weighed**: a further attempt after S3655, not enough because left by plan: it had T8 answer for the minutes and filed the other costs, which needed code. **The cause**: the logs held turns, tokens, processor time and memory,
  and no report set them beside one small task.
- **Taken**: `make pace JUDGE=review-tasks` prints a row for each finished task of 1 to 10 code lines (`costs.rs`), and question T11 of `review-tasks.md` judges them. Answers RN-245 with `checklist_read_cheaply`.
- **Taken**: a cost that no log holds is `unknown`. Disk written is so for every task, and S3684 is to log it.
- **Taken**: bars of T11 that do not move with the day's own middle, so that a slow creep of them all is seen. They are GUESSES from one day.
- **Rejected**: limits in `.settings/pace.json`: each is held to every task by the four-hourly look too, and these costs are asked of small ones alone, once a day.
- **Rejected**: a standing set of small tasks: the GM on 2026-12-28 (S2261) asked for the real ones.
- **Measurements**: `measurements/2027-01-01/s3681-small-costs/results.md`: `WRONG` on its first day, by tokens at the middle and two tasks of 70 and 97 turns.
- **Reopens**: T11 called wrong three runs running with nothing owed.

## The steps of a task log the bytes they wrote, and the table of small changes tells them (2027-01-01, S3684, `checklist_read_cheaply`)

- **Weighed**: a further attempt after S3681, not enough because left by plan: it printed disk written as `unknown` and filed this. **The cause**: a step's line held its processor seconds and no bytes.
- **Taken**: `wrote` beside `cpu` on the lines of builds, tests, tool builds, guard suites and a hand-in's end, by the same count of the kernel's (`rust/guard/shared/os/src/cpu.rs`).
  The checks that compile nothing, the picking of crates and a check's own first and last step say their seconds alone: they read, and write little but logs.
  Answers RN-245 with `checklist_read_cheaply`.
- **Taken**: no bar in T11 until whole tasks have been logged.
- **Rejected**: the sampler's walk of the processes in each tree: it sees none that lives between two samples, and a parent's count holds its ended children's too, so that sums count twice.
- **Rejected**: a word of its own for the shell's spans: a gate built before refuses or ignores either form. Such a gate writes a tool build's line without its processor seconds until it is built again.
- **Measurements**: `measurements/2027-01-01/s3684-disk-written/results.md`: 5,001,216 bytes told of 5,000,000 written, and 50.6 MiB for the build of one test program.
- **Reopens**: over a fifth of the small changes with known processor seconds have no disk written; or the disk's own count for an hour is over twice what the lines of that hour add up to.

## Each one-line change is held to the GM's minute by the daily checklist (2027-01-01, S3687, `checklist_read_cheaply`)

- **Weighed**: a further attempt after S3655 and S3681, not enough because a question was missing: both left the minutes to T8, whose mean of 6 passes a day of one-word fixes at 5 each. **The cause**: the GM's minute stood in a
  heading of a table and no question asked it.
- **Taken**: his words, "less than a minute at the absolute most", are of "the one word that's missing from a help message", and he speaks of "one-line changes". So they hold changes of 1 or 2 code lines, a line put in place of
  another counting as two (a GUESS), and not all of up to 10.
- **Taken**: each such change is held to it and no mean, since he says at the most. The program counts those not under it and tells where their minutes went (`costs.rs`); question T12 of `review-tasks.md` judges them.
  Answers RN-245 with `checklist_read_cheaply`.
- **Taken**: past it with an open task that names the cause is `FINE`, as in T11, since today each one is past it and one cause needs one task.
- **Rejected**: a limit of 1 for `work-min-to-10` in `.settings/pace.json`: it would hold a change of 10 lines to words said of one word.
- **Rejected**: a size of its own there, `work-min-to-2`: a limit there is held to a mean, and it would take these tasks out of `work-min-to-10`, by which earlier changes were judged.
- **Measurements**: `measurements/2027-01-01/s3687-one-line/results.md`.
- **Reopens**: T12 called wrong three runs running with nothing owed; or the GM says which changes his minute covers.
