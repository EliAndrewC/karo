## Promotion's runs of hook suites are a step of their own, and suites are counted (2027-01-01, F537.T29, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T28, not enough because a case was left: F537.T27 found that the slow runs of `check-tier:run` name no crate and filed this. **The cause**: that command runs the crates' tests or the hooks' suites, one a time, and
  both write the same line `run`, so the suites were held to the estimate and the usual time of the crates' tests, most of which are over at once; and only crates could be counted.
- **Taken**: the setting `mixed` names such a command and the steps whose lines tell its second kind; a run with one is the step `check-tier:run-of-suites`. A run that only picked suites is one too, or it would stay among those of crates.
  Answers RN-196 with `wide_gap_flagged`.
- **Taken**: the setting `named` counts a command's different `suite` lines, for estimates by `a suite` and `a changed hook's suite`. A suite told in parts counts once.
- **Taken**: the new step has no estimate yet. The blind reader gives it one; who built this had seen its times.
- **Rejected**: the estimate of `check-tier:run` raised or put by the suite. It would be wrong for the crates' tests, and an estimate is never raised because a step is slow.
- **Rejected**: every command told apart by its lines. `promotion-fix` does both kinds in one run, and `hooks-test` has an estimate for its suites already.
- **Measurements**: `measurements/2027-01-01/f537-t29-suite-runs/results.md`: slow runs of `check-tier:run` 28 to 0 in four days, 1 of the new step; the tail of the one and the `above` of `promotion:hooks-changed` are gone, no flag is new.
- **Reopens**: a slow run of `check-tier:run` is found by hand to be of suites, or a run of few suites is not called slow because others ran many.

## A large run may take less than its estimate times its amount (2027-01-01, F537.T30, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T27, not enough because a case was left: it counted the crates of a large promotion and let it take its estimate that many times, which it filed as this. **The cause**: a limit was reckoned from how many a run was of, and never from
  how long so many take; crates and suites go side by side.
- **Taken**: the setting `grows` gives each thing that is counted a power, 0.6 for crates and 0.8 for suites, both measured. Sixty crates may take 462 s and not 1,800; their usual run takes 122 s.
- **Taken**: the time for one of an amount, which the flags above and below go by, is reckoned by the same power, or a large slow run would still look quick there.
- **Taken**: the look scripts of F537.T26 to F537.T29 reckon the new limit, or they would call each run it finds a fault.
- **Rejected**: one power for all. By the crates' 0.6 the suites of `promotion:hooks-changed` were flagged above their estimate, and not by their own.
- **Rejected**: a power for each step. Only five steps have large runs enough to measure one, and a step fitted to its own times could never be found slow.
- **Measurements**: `measurements/2027-01-01/f537-t30-side-by-side/results.md`: slow runs of `promotion:rust-changed` 0 to 11 in seven days; two tails are new.
- **Reopens**: a large run is flagged that by hand took what so many crates or suites should; or a thing is counted whose work goes one after another.

## Every guard that runs and has no expected time is asked of first (2027-01-01, S3550, `expected_time_blind`)

- **Weighed**: a further attempt after F537.T03, not enough because a case was left: 27 of 47 live guards had no `hook:` row. **The cause**: a step was asked for only by its share of the time or its runs a day, and a guard's rows are split by event.
- **Taken**: `make step-times` names each such guard once, as `hook:<guard>`, before the other steps. They are few, and the watchdog judges by them.
- **Rejected**: lowering the `unestimated` figures: it would ask for every step that runs, and moves the figure for all steps.
- **Rejected**: estimates written by this task's builder: it had seen times.
- **Measurements**: `measurements/2027-01-01/s3550-guard-estimates/results.md`.
- **Reopens**: a guard still without a row a week after it first ran.

## Bugs filed against bugs fixed, a report and checklist of their own (2027-01-01, F537.T25, `bugs_against_fixes`)

- **Weighed**: a first attempt at asking it every day. The count is S1222's, `make task-origins`, which nobody was told to read.
- **Taken**: that report takes three things on, for bugs alone: filed for every ten fixed, the last seven days one by one, and how much the pile of open ones grew by kind of work. A fix that brought several is marked.
- **Taken**: its findings go before the slow steps (`first`), at most one task of them: they lose no step time, and the run of 2026-12-31 had over eight steps called wrong, so the reader of causes would never have come to them.
- **Taken**: the pile is asked about over three days as well. Read on the real record on 2027-01-01 it had fallen from 207 to 109 in the week, and had grown from 89 to 109 in the last three days, which the week alone hides.
- **Taken**: new bugs for every ten fixed are read at 2 days for this week and at 7 for the week before: no task finished this week is seven days old. That day the first was 0.5, with 2,163 of 2,288 origins not told, so `UNTOLD`.
- **Rejected**: the pile by crate: an open bug has no commit yet to tell its crate. The crates whose finished tasks brought follow-ups stand in the report already.
- **Rejected**: `make bug-origins` run by the review. It asks a model of every task that is no bug's, and one failed read would lose the report. Where too many origins are not told, the checklist calls the figure `UNTOLD`.
- **Rejected**: a total of all tasks filed and finished as a verdict: the GM, filing many is fine (RN-246).
- **Taken**: of the notes that waited for this (S3630): Answers RN-067 with `bugs_against_fixes`. Answers RN-076 with `bugs_against_fixes`.
  Answers RN-129 with `bugs_against_fixes`.
- **Reopens**: the same finding three days running with no task and no reason; or the new bugs for every ten fixed still `UNTOLD` two weeks after the landing.

## The first two runs cost 1.72 and 3.62 million tokens, and the limit stays at 5 million (2027-01-01, F537.T19, `run_after_a_days_tasks`)

- **Weighed**: a first attempt at measuring a run; F537.T05 turned the review on and left this, no run having been made. The guess was 2.9 million. **The cause** of the spread: new steps to be given a sentence, 2.57 million of the second run and 0.41 of the first; checklists and causes took 1.31 and 1.05.
- **Taken**: both measured figures stand in plan D7, dated, with what made them differ. The second run began by itself 8 s after the day's worth of tasks was reached, and ended after 18 minutes.
- **Taken**: no task was filed on an ordinary compile, the `Reopens` of F537.T05: the cheap reader let such tails through, and the cause reader stopped them.
- **Rejected**: a lower limit: one run is no average, and the cause reader alone may take 6 million (F537.T01).
- **Measurements**: `measurements/2026-12-31/f537-t19-first-run/results.md`.
- **Reopens**: a run reaches its 5 million before its checklists are read, as about 190 new steps at once would make it, or `make process-review-report` shows one that never closed.

## A run that ends wakes the session once (2027-01-01, S3460, `run_after_a_days_tasks`)

- **Weighed**: a first attempt at this trouble. F537.T01 files a run that never closed as a task, at the next start, and says nothing of one that ended. **The cause**: the closing row and page were written to files, and no line of the lane's log asked anything of the session.
- **Taken**: the closing row keeps its words (`tell`: the run's line and its page), and the runner's next sweep writes them as an `owed` line. That line is itself the record that the run was told, so a runner started again repeats nothing.
- **Taken**: it asks for an act, to tell the GM, so it is no `info` line (`COORDINATOR_KEPT_AWAKE.woken_only_to_act`).
- **Taken**: a run with nothing after its start or its last answers for half an hour (the bound a reader has) is told as broken off. The task for it is still filed at the next start.
- **Taken**: it is told while the review is switched off too: a run at work then still ends.
- **Rejected**: the note that waits for the session's next answer (`shown::to_tell`): it wakes nobody.
- **Rejected**: a mark of its own beside the line: a runner cut off between the two would tell it twice.
- **Measurements**: `measurements/2027-01-01/s3460-told/results.md`.
- **Reopens**: a run that ended and that the session was not woken for, or was woken for twice.

## A checklist for validation, asked where a validation or a practice run ended in the hours (2027-01-01, F537.T07, `checklist_read_cheaply`)

- **Weighed**: a first attempt at asking it of validation; F537.T04 wrote the lists for tasks and promotions and left this one by plan. **The cause** that settings alone would not do: `make validation-report SINCE=` read the lane's batches and no practice run, so the daily run would have skipped its list after each.
- **Taken**: a stretch tells each practice run whose last step ended in it, by its own text whole, in no figure of the batches. One that cannot be read is named with why, whenever it was, since its times are not known.
- **Taken**: a stretch has in its figures the batches that were over in it, also one begun before it. By their beginning alone a batch under way as the daily run starts would be told by no run.
- **Taken**: seven questions: the whole (RN-161, RN-232), the stage that held it up, red to mended (RN-090), work done twice, a stage alone, time no step covers, and ends short of `main`. The bars are GUESSES but the 24 minutes of V3.
- **Rejected**: questions on the trend over weeks, the hours `main` stood (RN-232) and faults in crates built on a changed one (RN-051, RN-175): the report holds none of them. The list says so.
- **Rejected**: a practice run's `TEXT=` named in the stretch for a further command: the review follows one name, and there may be several runs.
- **Measurements**: `measurements/2027-01-01/f537-t07-validation/results.md`: two readings of one practice run, the same word on all seven.
- **Taken**: of the notes that waited for this (S3630): Answers RN-090 with `checklist_read_cheaply`. Answers RN-161 with `checklist_read_cheaply`.
- **Rejected**: a standing breakdown of a repair that stays within the 24 minutes of V3 (RN-090, S3651): V2 names `repair` and its longest step once it holds one up for over ten minutes and over a third of the whole, 468 T252 took such repairs apart once, and `make fixup-builders` does it again when asked.
- **Reopens**: `look.py` beside it counts a run that passed one over; or a bar is found wrong at the first validation that moves `main`. A practice run is `UNTOLD` on V3, which `UNTOLD` of `make process-review-report` counts.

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
