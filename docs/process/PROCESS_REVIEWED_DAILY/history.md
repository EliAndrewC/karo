## The notes that waited for this review are met by it (2026-12-31, S3370, `run_after_a_days_tasks`)

- **Weighed**: a first attempt; the notes asked for someone who looks unasked, and until F537.T05 nobody did.
- **Taken**: no rule changes. Answers RN-001 with `run_after_a_days_tasks`. Answers RN-002 with `run_after_a_days_tasks`.
  Answers RN-020 with `run_after_a_days_tasks`. Answers RN-021 with `run_after_a_days_tasks`. Answers RN-022 with `run_after_a_days_tasks`. Answers RN-023 with `run_after_a_days_tasks`.
  Answers RN-024 with `run_after_a_days_tasks`. Answers RN-042 with `run_after_a_days_tasks`. Answers RN-044 with `run_after_a_days_tasks`. Answers RN-074 with `run_after_a_days_tasks`.
  Answers RN-121 with `run_after_a_days_tasks`. Answers RN-131 with `run_after_a_days_tasks`. Answers RN-192 with `run_after_a_days_tasks`.
  Answers RN-238 with `run_after_a_days_tasks`.
- **Reopens**: F537.T08 finds that the tasks it files do not help.

## A guard's runs on tool calls are counted by time, and its usual time judged (2026-12-31, F537.T14, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T02, not enough because a case was left: it rejected the times of guards on tool calls, which were kept only where they were slow. **The cause**: nothing kept the time of a
  quick run, since a row for each guard of each call would be dozens a call.
- **Taken**: each hook adds its guards' times to counts in `guard-times/` beside `stop-timing.tsv` (`karo_os::guard_times`), 120 sizes of time an eighth apart, a file for every ten minutes. Kept 15 days.
- **Taken**: ten minutes and not the hour that the task named: the load is taken out of a slot as a whole, and of hours none could be judged on 2026-12-26.
- **Taken**: a step for each guard and event, `hook:<guard>:<event>`, held to the estimate of `hook:<guard>`. What a guard does before a call and after it differ, and a median of both would jump between them.
- **Taken**: slow runs of these steps are told on a day where they lose 10 s or more (`slower.loses`), not from three runs on. The guards of a Stop, which keep every run, laid out to 25,000 runs a day: three slow
  runs name 30 of 71 guard days, 10 s names 25, slow runs of 1 in 100 name 24 (`tails.txt`). The seconds also name a rarer and dearer tail, which a share does not.
- **Rejected**: no slow tail at all, as the watchdog judges a guard's slow calls: it names a hook only past 3 s (`SLOW_S`), and a call under 1 s keeps no row. A guard of 5 ms that takes 0.5 s on one call in ten would be named by
  nobody. The plan review found it.
- **Taken**: `in-another` names the guards of a Stop and of a prompt, whose seconds lie in `hook:Stop` and its like and were added twice in the total.
- **Rejected**: the counts as text: 70 ms a call for a full slot on the loaded machine, against 0.37 ms for counts at fixed places.
- **Rejected**: waiting for a file's lock. A hook that finds it held counts in the next of eight files.
- **Measurements**: `measurements/2026-12-31/f537-t14-guard-times/results.md`.
- **Reopens**: a flag on one of these steps that came from another mix of tools and not from a slower guard; or `guard-times/` writes seen among a hook's slow parts.

## A slow tail is judged by the figure it was filed with (2026-12-31, F537.T15, `run_after_a_days_tasks`)

- **Weighed**: a further attempt after F537.T01, not enough because a case was left: it asks `make step-times STEP=<step> OF=tail` for a tail, which told the last day's loss, where the flag and the task hold the mean of three days. **The cause**: one figure was reckoned in two places.
- **Taken**: `OF=tail` tells the flag's loss, over the flag's days. `VARIES` compares stretches that share no day, as those that overlap differ too little.
- **Taken**: a tail is read 96 hours after its landing, not 48, so that none of its three days comes from before (`look-tail-after-hours`). A longer `tail.days` in `.settings/step-times.json` needs more.
- **Rejected**: to file the last day's loss in place of the mean: slow runs are rare, and a day without one would be called a mend.
- **Measurements**: `measurements/2026-12-31/f537-t15-tail-figure/results.md`.
- **Reopens**: a task on a slow tail is called a help or no help on its page, and its reader finds the opposite.

## What loads into each main session, read once a month (2026-12-31, S3442, `start_load_read_monthly`)

- **Weighed**: a first attempt at this trouble: `make rule-history` names none. S3238 set what one start leaves out, by hand and once. **The cause**: each line was put in for a good reason of its own, and nobody weighs the whole again.
- **Weighed**: the look at standing things every 30 days (`DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at`). It asks question 3 of `aim.md` of settings and rules, by date alone, and does not see a text grow.
- **Taken**: one more report of this review, with a checklist of its own. The run, its limits, its two readers and its filing stand already; only the report and the question whether it is due are new.
- **Taken**: the lists and the hooks' text come from the session's own transcript, at its last start, since settings leave out some of what the files hold.
- **Taken**: a finding on the GM's own file is told to them in the next answer and never filed, and the program sees to that by the line it names, whatever the reader wrote.
- **Taken**: a reading counts once its run has closed, with each question answered and each finding looked into. The plan review saw that a reader that died would else have put the next off by a month.
- **Taken**: its questions lead (`first` in the settings), four at most and once a month. The one run on record called 191 findings wrong and looked into 8, the last at 0.95 in 100, where these stand near 0.1: they would never have been asked of, and
  the whole read again each day.
- **Taken**: a finding on a line of ours and one of the GM's, two that disagree say, is told to them and filed for our page alone.
- **Taken**: the cheap reader calls a part by one of four words and only the questions are wrong, so that 58 parts do not take the eight places the stronger reader has.
- **Taken**: the stronger reader's answer may name any numbered line of the run. Before, one that named a line nobody had called wrong was thrown away whole, though its instructions ask for such names.
- **Rejected**: an agent and a schedule of its own, which would be one more thing to keep.
- **Rejected**: a limit on the bytes, as `check md-size` has for a page: it stops the one who adds last, whether or not that line is the one to go.
- **Reopens**: the whole stands over a tenth above 31,926 bytes with a reading behind it; or a cut is put back because a session went wrong without it.
- **Measurements**:
  - `2027-01-01T02-30-00Z`, whether the cheap reader answers the new checklist (`measurements/results/2027-01-01T02-30-00Z/answers.md`): all 58 lines and four questions in one reading of 37 s.

## Sentences are asked for eight steps at a time, those with the most time first (2026-12-31, F537.T23, `expected_time_blind`)

- **Weighed**: a further attempt after F537.T01, not enough because a case was left: it put every step with no estimate into one asking, and the first run had 53. **The cause**: an agent's reply comes whole at its end, and what it read is counted again each turn, so one asking of many steps reaches its share before it has said a word.
- **Taken**: `steps-an-asking` in `.settings/process-review.json`, 8 (a GUESS): an asking that is ended loses eight steps and the next goes on. All are still asked for in one run, and their sizes together after the last sentence.
- **Taken**: `make step-times TEXT=1` lists them by their time, not by name, so a run that stops early has asked for those that matter most.
- **Rejected**: a larger share: the same loss at a higher price, as soon as more steps are new.
- **Rejected**: taking what was written before the end: the agent had written no sentence.
- **Rejected**: asking a lost eight again in the same run: the next run asks for them anyway.
- **Measurements**: `measurements/2026-12-31/f537-t23-sentences-lost/results.md`.
- **Reopens**: an asking of eight is ended at its share; or askings for sentences leave a run too few tokens to read its checklists.

## Each check of `make static` is a step of its own (2027-01-01, F537.T16, `expected_time_blind`)

- **Weighed**: a further attempt after F537.T03, not enough because a case was left: it called `static:static` unclear twice and filed it. **The cause**: a step was named by its command and the log's step alone, and this one step is 22 different checks.
- **Taken**: `make step-times` names such a line by what its field `name` says, `static:check-tree-scans`. Which lines and which field stands in `.settings/step-times.json` (`apart`).
- **Taken**: a name ends at the first option, since `rust lint --own <commit>` would else be a step for each commit. Its words are joined by dashes, so that `STEP=` needs no quotes.
- **Taken**: the estimates are left to the daily review, which asks for them blind. Whoever built this had seen the times.
- **Rejected**: another step in the log's line: `attribute.rs` and the lane's stream find a red check by the step `static`.
- **Rejected**: every step with a `name` told apart: a hook suite or a tool's build is one kind of work on another object, and one estimate fits it.
- **Measurements**: `measurements/2026-12-31/f537-t16-static-checks/results.md`.
- **Reopens**: a check's name takes a changing value that is no option's, so that steps of one run each pile up; or another step is called unclear for holding different work.

## Settings that develop's program cannot read give way to develop's own (2026-12-31, F537.T17, `run_after_a_days_tasks`)

- **Weighed**: a first attempt at this trouble. **The cause**: the lane's runner works in the coordinator's tree, at staging, with develop's build of the program. A change that takes a field out of `.settings/step-times.json` changes the
  file there hours before the program, and a program that lacks a field it needs reads nothing. Seen at 22:09Z that day by hand, after 4866bf879c; no run of the runner's own is known to have met it.
- **Taken**: where the tree's file cannot be read, `make step-times` reads the one on develop, which is of the same commit as the program or close to it, and a `LEFT` line says so.
- **Rejected**: a default for a missing field: each field taken out would need one in the program that stands on develop already, and a limit nobody wrote would raise flags.
- **Rejected**: a run put off until its steps can be read: a day's flags would wait for a promotion, which nothing in them needs.
- **Rejected**: develop's file always: a builder who changes a limit would not see what it does.
- **Reopens**: a daily run says `skipped: the steps' own times:` with a field or a form of `.settings/step-times.json` as the reason.

## A slow run is also past what its step was estimated to take (2026-12-31, F537.T18, `wide_gap_flagged`)

- **Weighed**: a further attempt after F537.T05, not enough because a case was left: it left out two false lines and filed this. **The cause**: a run was slow at ten times the usual one, and where most runs have nothing to do that line lies far inside the time of the real work.
- **Taken**: a run is slow where it is ten times the usual one and past the top of its step's size, times the amount it was of. A step without an estimate stays as it was. The same holds for a guard's counted runs.
- **Taken**: what a slow run lost is counted from the estimate where that is more than the usual time, or the expected work would be told as lost.
- **Taken**: `a changed crate` is counted by the field `crates`, as `a crate` is.
- **Taken**: `make:quiet-job` is no step: `leave-out` now takes calls too, as `call make:<command>`. It runs what it is given and has no time of its own.
- **Taken**: the estimate is the one that stands when a day is added. One written later reaches the kept days by `AGAIN=`, and a slow tail within its three days.
- **Rejected**: every slow run's time kept in the day's line, to be weighed as the page is made: a line would hold hundreds, for a change that settles in three days.
- **Measurements**: `measurements/2026-12-31/f537-t18-real-work/results.md`: 788 and 674 slow builds became 4 and 13; no flag of another kind changed.
- **Reopens**: a step is found slow by hand that bears no flag because its estimate is too high; or a tail is flagged for runs that had more work, and not by their amount.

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
