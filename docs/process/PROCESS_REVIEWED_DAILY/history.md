## Flags worked out from days that have ended (2026-12-31, F537.T02, `wide_gap_flagged`)

- **Weighed**: `make rule-history` holds no earlier attempt at this rule. The figures `crates-tests-slower` and `crate-times-usual` of `TARGET_TIME_RATCHETED` ask some of it, each of one kind of step
  and with a week that moves on, so that a crate that stays slow becomes its own past.
- **Weighed**: judging a whole day by its mean load. On six of the nine days that have samples the usual minute was past the slowdown that can be taken out (2.24), and those days would have told nothing.
- **Taken**: each run is divided by the load of its own minutes, and only runs under that slowdown are judged: the quiet minutes of a busy day tell what a step takes.
- **Taken**: only days that have ended are judged, and what stands is worked out from the kept days each time, so that no morning raises a flag that the evening takes back.
- **Taken**: a step below its size ends only by two days running past 1.5 times that size's top (GUESS). The plan ended it at the line that raised it, where a step on the line comes and goes.
- **Taken**: a slow tail ends only by three days that hold five runs or more (GUESS). In the first replay of 2026-12-24 to 30 it ended on two days of 4 and 2 runs and came back, and two tests' `below` ended by one day.
- **Rejected**: a slow tail raised only from a loss of 10 s a day, as a slower step is. It hid 56 of the 127 steps with three slow runs or more in the days kept for 2026-12-28 to 30, uncounted, `hook:finished-run-hooks` with 8.8 s against
  a usual 0.006 s among them, and a rare broken case is what this flag is for. The page puts what loses most first instead.
- **Taken**: the lines before and after a followed run, which name no run, are put to the run they stand about by the clock. Taken for a run of their own they made the flag that lost most, `make:builder-checks`,
  20,041 s a day, out of runs of up to 11.8 days that never were.
- **Rejected**: raising `above` at twice the size. Of 17 steps somebody once found too slow (the 16 owed a mend in `docs/process/quiet-times.md`, and the test crate of `S2308`) three times the size names 4 and twice names 6, and of the 3
  there with no mend known neither names one. But on the week to 2026-12-30 three flags came, went and came again at twice, and none at three times. Most of the 13 it does not name are parts of a step it names, or within three
  times their size; the crate of `S2308` ran only under too heavy a load to be judged.
- **Rejected**: the times of guards on tool calls. They keep a time only where they were slow, which would tell a hook's worst runs as its usual one.
- **Reopens**: a flag comes, goes and comes again within a week for more than one step in a hundred.

## A daily look back that reads numbers, with a cheap reader first (2026-12-31, F537.T04, `checklist_read_cheaply`)

- **Weighed**: whether the look back that failed before should be tried again. `make rule-history` prints no earlier attempt at this rule. The first try, of which the GM says over 80 in 100 did harm
  (`specs/open/features/537-process-reviewer/request.md`), asked agents for improvements and had no measurements; the hourly step-back, stopped on 2026-10-21, was a second kind of look
  (`docs/process/audits/hourly-step-back.md`).
- **Weighed**: where it belongs, by `docs/process/placement-checklist.md`. `TARGET_TIME_RATCHETED` holds a target to a number pinned beforehand and its look counts what a task did needlessly;
  `BUILDER_STEP_WEIGHED` weighs a step before it is let in; `STOP_HOOKS_TIME_BUDGET` and `COORDINATOR_KEPT_AWAKE` are alarms at the moment; `DECISION_REMEASURED_AT_TRIGGER` looks at one change. Each
  answered no to both questions: none sets a step beside what it should take, and changing one weighs no other again.
- **Weighed**: how others do it was not looked up: the shape is the GM's.
- **Taken**: `expected_time_blind`, `wide_gap_flagged`, `run_after_a_days_tasks`, `checklist_read_cheaply` and `one_judge_a_figure`, which the plan's D1, D2, D4 and D5 settle. The programs behind the first
  three come with F537.T03, T02 and T01, the last with F537.T06.
- **Taken**: six questions on tasks and five on promotions. Validation's come with F537.T07.
- **Taken**: the cheap reader has no commands and is told to read no code, so that it cannot explain a slow step away. The stronger one has both.
- **Rejected**: a third word for a question that the report cannot answer: it stands as `FINE not told:` with what is missing. Calling it wrong would start the stronger agent on every such day.
- **Rejected**: questions on crates compiled for nothing, red checks and waits: the four-hourly look judges them.
- **Rejected**: an agent of the stronger kind for each finding: in the trial two findings had causes that one reading of the same log gave.
- **Reopens**: over half of the last ten tasks filed did not lower their figure; or F537.T05 finds that the cheap reader passed a line that was wrong.
- **Measurements**:
  - `2026-12-31T20-23-00Z`: the fault put into a page of real steps was called wrong by the cheap reader in 2 of 2 readings, and its 3 sound lines fine in both. The stronger one, given 8 findings, went to
    the log and said that the line's count was false: 0.6 s, not 6.4. It took 292 s and 1.4 million tokens, a cheap reader 11 to 15 s and 27,500 to 29,900.

## The first estimates, made blind (2026-12-31, F537.T03, `expected_time_blind`)

- **Weighed**: the `should` of `rust/gate/crates/checks/builder-steps.json`: its author knows the step's code and often its time, and it stands only for new steps of a builder.
- **Weighed**: one agent for both the sentence and the size. It would have read the code before it gave the size.
- **Taken**: two agents. `step-sentence` reads our help lines and code and writes only what a step accomplishes; `step-estimate` sees that sentence and has no tools.
- **Taken**: a wait for a free place is estimated as if the place were free. A wait for something that only happens now and then is left out, and the row says so.
- **Rejected**: a number of seconds in place of six sizes: it would claim more than such a sum can say.
- **Rejected**: a sum close to a size's end taken as the next size. It kept sizes steadier from one asking to the next, but raised the line at which a slow step is flagged up to ten times.
- **Rejected**: a sentence on a tool's build that said how much is built again today. The estimator then expected that much, and the slow builds looked right.
- **Reopens**: over two of ten flags read by hand turn out to need their time.
- **Measurements**: `2026-12-31/f537-t03-first-estimates/results.md`: 261 steps, holding 93.2 in 100 of seven days' step time; two askings gave 192 of 212 steps the same size and the others the next.

## The run begun by the runner, one agent after another (2026-12-31, F537.T01, `run_after_a_days_tasks`)

- **Weighed**: a first attempt at this rule; the four-hourly look (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`) is the pattern, and shares the start and the end of a reader with it (`one_reader.rs`).
- **Weighed**: whether every agent is ended at a share of the tokens. The plan review showed twice that a reader like the one for causes would often be ended with nothing answered: `pace-look` used up to 6.07 million.
- **Weighed**: the agents side by side. The limit could then not hold between them, and nobody waits.
- **Taken**: the program holds the order of the agents and all answers; the runner starts what the last row asks for, counts its tokens and hands its last message back. The cheap agents have a share each, the
  cause reader only its time. A run past its limit ends and names what nobody answered.
- **Taken**: it is kept off in `.settings/process-review.json` until F537.T05.
- **Reopens**: `make process-review-report` shows a run past 8 million tokens, or one that never closed.

## Turned on, with two false lines left out (2026-12-31, F537.T05, `wide_gap_flagged`)

- **Weighed**: whether to keep the review off until the slow tails are mended (F537.T18), since of the ten flags that lose most 3 were wrong and 4 not settled. It is on: nothing is filed before the cause reader has gone to the log, which it did in the trial of F537.T04, and at most three tasks
  a run. Whether that holds in a real run is for F537.T19.
- **Taken**: `watchdog:task-add:start` and `shared-fill` are left out: each line holds the time of other steps, or none's.
- **Rejected**: another value of `tail.times`: ten times the usual run, or any other number, cannot tell a build that had work from one that is slow.
- **Reopens**: F537.T19 finds a task filed on a flag of ordinary work.
- **Measurements**: `2026-12-31/f537-t05-flags-read/results.md`: 3 of ten flags right, 3 wrong, 4 not settled; `FLIPPED 0` over seven days.

## The changes that did not work out, a fourth report and checklist (2026-12-31, F537.T11, `short_changes_asked`)

- **Weighed**: a first attempt at this trouble: each look back judges one change by itself, and nobody asked what several that fell short share. **The cause**: the records stood in some 160 files that no one read together.
- **Weighed**: the day's question of what nobody measured (`DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily`). It asks of one change what was left unmeasured, so it stays as it is.
- **Taken**: a program counts from the records, and the cheap reader answers four questions. What the program can settle it settles: the sum for chance, and what became of each change.
- **Weighed**: a word of its own for a change whose task was withdrawn, 82 of 126. The plan review showed what that hid: 34 such tasks had been joined to another, some of them still open.
- **Taken**: a withdrawn task's reason is read into the four outcomes by the words in `ends` of `.settings/process-review.json`, and one joined to another task has that one's outcome. Words that fit none count as let go, with the reason beside them.
- **Taken**: a finding on several changes is ranked by the tokens that they and their mends took, so that it can stand before a slow step among the three tasks a run files.
- **Taken**: the bar for compiles comes from what a change of 50 lines needs, 5 (GUESS), and counts lines of tests with lines of code, since either asks for a compile.
- **Rejected**: a new agent that judges each change anew: the look back did that with the figure in hand.
- **Rejected**: the lines on the run's own page: 126 of them would be read by every other reader too.
- **Reopens**: the checklist calls the same thing wrong three days running and no task comes of it, or its reader passes a made-up three of a kind.
- **Measurements**:
  - `2027-01-01T00-40-00Z`, whether the cheap reader answers the new checklist (`measurements/results/2027-01-01T00-40-00Z/answers.md`): all 126 lines and four questions answered in one reading of 14 s, three made-up changes of one fault named, a task of 11 compiles for 50 lines called wrong and one of 3 not.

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
