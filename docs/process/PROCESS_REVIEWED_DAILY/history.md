## Only a removal that landed has taken a change out (2026-12-31, F537.T20, `short_changes_asked`)

- **Weighed**: a further attempt after F537.T11, not enough because a plain bug: `Tasks::end` took the word `mended` of a removal's task for its landing. **The cause**: `of_task` gives that word for a task that landed and for one withdrawn because the trouble was mended or already built, and the caller could not tell the two apart.
- **Taken**: `Tasks::done` asks the task's file itself: closed on both branches and not withdrawn. A removal that was withdrawn is told by its reason, as any other task is.
- **Taken**: a removal that landed is called taken out also where the rule went with it and a mend of the change is still open; that case read OPEN.
- **Taken**: a removal withdrawn because its rule is gone still reads as taken out: the change is gone, by another's hand.
- **Rejected**: an outcome of its own for a withdrawn mend: every other caller treats the two alike, and the report's four words would be five.
- **Reopens**: `look.py` in `measurements/2026-12-31/f537-t20-removals/` counts a change called taken out whose removal was withdrawn.

## A figure that varies too much is read again until it can be told (2026-12-31, F537.T21, `run_after_a_days_tasks`)

- **Weighed**: a further attempt after F537.T15, not enough because a case was left: its results name 4 of 20 tails that vary by more than they lose, so that a fall to 0 s is called no help. **The cause**: how far
  a figure varies is read after the landing, over 14 stretches that still hold the days before it, the mend's own fall among them.
- **Taken**: where a figure did not fall by more than it varies, and varies by more than half of what it was (`varies-too-much`, a GUESS), the page says `not settled`, and the next run reads it again. It counts neither as a help nor as none.
- **Taken**: 408 hours after the landing (`settled-after-hours`) it is judged whatever it varies by. A tail's 14 stretches of three days reach back 16 days, so by then none of them comes from before. A tail that still
  swings so has its slow runs still, and did not get better. A longer `tail.days` in `.settings/step-times.json` needs more.
- **Rejected**: to wait only where it varies by more than the whole loss: a fall from 3,521 to 200 s with 3,400 from day to day would still be called no help.
- **Rejected**: to wait 17 days with every task: one on a steady figure that did not help would stand two weeks longer.
- **Rejected**: to keep how far it varied when it was filed, and judge by that: for those 4 it was more than the loss then too.
- **Measurements**: `measurements/2026-12-31/f537-t21-tail-varies/results.md`.
- **Reopens**: a task called no help after 17 days whose slow runs are found to be gone, or one still `not settled` after that.

## A reader is asked only of steps that lose enough, and what nobody was asked is counted apart (2026-12-31, F537.T22, `checklist_read_cheaply`)

- **Weighed**: a further attempt after F537.T04, not enough because a case was left: it was tried on a page of four lines, and the first real one had 224. **The cause**: the program put every flag before the reader, whatever it lost, and the
  reader was told to call each `WRONG` but for three cases. So 188 came back, mostly with the line's own figures as the reason. The page then took every finding with no cause for an unanswered one, though eight at most are asked about.
- **Taken**: a step that loses under 2 in 1,000 of a day's step time has no number (`worth-a-look`). The page names it with its loss and its median, since question T1 may find one cause behind many small ones.
- **Taken**: of two lines that hold the same seconds one is `WRONG`, and the reason says why the step's purpose should not need the time.
- **Taken**: `not answered` holds only what an agent was asked and did not say, or a run cut short before its reader of causes. What was past the eight is a count, `called wrong and not asked about`.
- **Taken**: a slow tail's line says how many runs were slow and names one, since its loss is that of several days and its `longest` of the last day alone.
- **Rejected**: a fixed number of seconds: a day's work grows and shrinks.
- **Rejected**: the reader told to call eight wrong at most: it would hide that more were, and the program orders them by loss already.
- **Rejected**: more findings for the stronger reader: eight took it 1.2 million tokens, and a run files three tasks.
- **Measurements**: `measurements/2026-12-31/f537-t22-sifted/results.md`.
- **Reopens**: a step found by hand to be worth a mend stood only among the names; or the reader still calls over 16 steps wrong in a run.

## A question that its report cannot answer is `UNTOLD`, and promotion's whole report is asked for (2027-01-01, F537.T24, `checklist_read_cheaply`)

- **Weighed**: a further attempt after F537.T04, not enough because a case was left: it saw to it that such a question starts no dear agent, not that it reads as passed. In the first run P2 to P5 stood as `FINE not told`.
  **The cause**: `.settings/process-review.json` asked for the promotions' report by `SINCE=` alone, which prints its opening. The older form that the task was filed for lacked none of the parts asked about.
- **Taken**: the whole text is asked for by `TEXT=`, as the tasks' is; and the words for a day with no promotion are those that the report prints.
- **Taken**: a third word, which the page and the run's line name as not passed and `make process-review-report` counts. `FINE not told` is read as the same, since the agent's page and the program reach the runner at different times.
- **Taken**: the page says where a report was made by an older form, or its opening alone was asked for.
- **Rejected**: such a question called `WRONG`: it would start the dear agent on each such day, as F537.T04 found.
- **Rejected**: develop's own form in place of the last one that read, as `make step-times` does: that one had every part.
- **Reopens**: the same question is `UNTOLD` in two runs one after the other, and nobody mended its report or the question.

## The lines of one command's programs are one run (2027-01-01, S3420, `wide_gap_flagged`)

- **Weighed**: a first attempt at this trouble, which S3102 brought with it: since then each program that a make starts writes a line `run`, and all begin where the make did. **The cause**: `read.rs` took each line for a run of its own, so the same minutes counted once for each program.
- **Taken**: lines of the step that the settings call `whole`, of one make, tree and process number, whose times overlap are one run, told by the line that ended last, its exit too. It holds for every make, and for the days already logged once they are read again.
- **Rejected**: each program's line begun at its own start: the time between two programs would have no name, which S3102 mended, and a make's whole would be told nowhere.
- **Rejected**: a red line making the whole red: a recipe asks some programs a question whose answer is exit 1, and 42 makes of two days would have been left unjudged.
- **Measurements**: `measurements/2027-01-01/s3420-run-once/results.md`.
- **Reopens**: a `:run` step of `make step-times` tells more runs in a day than makes of that name ran.

## An amount may be several of what a line counts (2027-01-01, F537.T26, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T18, not enough because a case was left: it held a run to its estimate times its amount, and nine estimates are for `one or two crates`, which it filed as this. **The cause**: the setting `amounts` gave words a field to count by, and could not say that one amount is two of it; words it did not know counted as one a run, in silence.
- **Taken**: each of `amounts` names a field and how many of it one amount holds. A run of twenty crates is ten times one of one or two; a run of one is a whole one, or it would be held to half the time.
- **Taken**: the words are a form with a `*`, `* of one or two crates`, so that an estimate written later for another work of one or two crates is counted too.
- **Rejected**: the estimates put as `a crate`. They are worked out by a reader that sees no times, and a run of two crates would be let take twice what was estimated for it.
- **Rejected**: 3 crates as two whole amounts. It lets a run take a third more than its share.
- **Measurements**: `measurements/2027-01-01/f537-t26-one-or-two/results.md`: slow runs of `make:builder-checks` 91 to 48 in three days; no flag changed.
- **Reopens**: an estimate for some other number of crates, or of another thing the lines count, is found counted as one a run.

## A command is of the crates that its steps worked on (2027-01-01, F537.T27, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T26, not enough because a case was left: it counted a run by the field `crates` of its own line, and filed the four steps whose lines have none as this. **The cause**: the line of a whole command, a call and
  a line of the lane's log are written by programs that do not know the crates; the command's own tests and lints each name theirs on a line beside it.
- **Taken**: where a run's line has no count, `worked.rs` counts the different crates on the `test`, `lint` and `cover-run` lines of its command: by tree, run and time for a whole command, by session and time for a call, by time for a stage.
- **Rejected**: a run's lines put together by its number alone. The number comes again within days, and a slow run of no crate was given the 24 of another.
- **Rejected**: a count written by each program on its own line. It would need an edit in each writer and say nothing of the days already logged.
- **Rejected**: counting every line that names crates. `kept-read` names all 88 that were looked at, so a run that tested one would be let take 44 times its estimate.
- **Measurements**: `measurements/2027-01-01/f537-t27-other-lines/results.md`: slow runs of `promotion:rust-changed` 22 to 2 in four days; one flag gone, no new one.
- **Reopens**: a run of these steps is found slow by hand that bears no flag because its crates were counted too many.

## A flag that a low power cap alone may have raised is marked and files no task (2027-01-01, S3486, `wide_gap_flagged`)

- **Weighed**: a first attempt at this trouble. **The cause**: a run's load is taken out of its time and the processor's speed is not, so a night without an ice pack reads as slower steps.
- **Taken**: a day's line says how many of its judged and its slow runs ran at 20 W or less. A flag is marked where half or more of its runs did and what they are held against did not.
- **Rejected**: every flag with such runs marked: some half of all samples are at 20 W or less, so a real slowdown would be filed by nobody (the plan review).
- **Rejected**: the time put right by the speed: S2330 asks whether it may be.
- **Reopens**: a step found slow by hand whose flag was marked.

## A tool build is of the crates that had a reason of their own (2027-01-01, F537.T28, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T27, not enough because a case was left: it filed ten steps estimated by the crate that had no count as this. **The cause**: one amount could be read from one field, `crates`, and a tool build's line tells its
  crates in another, `units`; a format's and a lint-fix's lines were not among those counted for their command; the lane's compile check named none at all.
- **Taken**: a line without `crates` is of the different crates in the list that the setting `built` names, those left out whose reason is only another crate. The estimate is for a changed crate, and holds what stands on it.
- **Taken**: a step may count for one command alone, `format:format`. Counted everywhere, the format of a whole gate would make each gate one of 90 crates.
- **Taken**: a call is also of what its session's lines within it name, in no whole command: the formatter writes no line of a whole, so `make:format` had still no count.
- **Taken**: `make rust-compiles` writes the crates it checked; `a family of crates` is three, as its estimate reckons.
- **Rejected**: every crate that a build made, its `rebuilt`. One edit low in the tree makes up to 87 again, and such a build, the dear one, would be let take 87 times its estimate.
- **Rejected**: a tool build counted to the followed command it stood in. The tasks' own crates are that command's amount, and not those of the tool.
- **Measurements**: `measurements/2027-01-01/f537-t28-tool-builds/results.md`: slow runs of `rust:tool-build` 194 to 165 in four days; no flag changed.
- **Reopens**: a tool build is found slow by hand that bears no flag because its crates were counted too many, or cargo words its reasons otherwise.

## Promotion's runs of hook suites are a step of their own, and suites are counted (2027-01-01, F537.T29, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T28, not enough because a case was left: F537.T27 found that the slow runs of `check-tier:run` name no crate and filed this. **The cause**: that command runs the crates' tests or the hooks' suites, one a time, and
  both write the same line `run`, so the suites were held to the estimate and the usual time of the crates' tests, most of which are over at once; and only crates could be counted.
- **Taken**: the setting `mixed` names such a command and the steps whose lines tell its second kind; a run with one is the step `check-tier:run-of-suites`. A run that only picked suites is one too, or it would stay among those of crates.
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
- **Reopens**: the same finding three days running with no task and no reason; or the new bugs for every ten fixed still `UNTOLD` two weeks after the landing.

## The first two runs cost 1.72 and 3.62 million tokens, and the limit stays at 5 million (2027-01-01, F537.T19, `run_after_a_days_tasks`)

- **Weighed**: a first attempt at measuring a run; F537.T05 turned the review on and left this, no run having been made. The guess was 2.9 million. **The cause** of the spread: new steps to be given a sentence, 2.57 million of the second run and 0.41 of the first; checklists and causes took 1.31 and 1.05.
- **Taken**: both measured figures stand in plan D7, dated, with what made them differ. The second run began by itself 8 s after the day's worth of tasks was reached, and ended after 18 minutes.
- **Taken**: no task was filed on an ordinary compile, the `Reopens` of F537.T05: the cheap reader let such tails through, and the cause reader stopped them.
- **Rejected**: a lower limit: one run is no average, and the cause reader alone may take 6 million (F537.T01).
- **Measurements**: `measurements/2026-12-31/f537-t19-first-run/results.md`.
- **Reopens**: a run reaches its 5 million before its checklists are read, as about 190 new steps at once would make it, or `make process-review-report` shows one that never closed.
