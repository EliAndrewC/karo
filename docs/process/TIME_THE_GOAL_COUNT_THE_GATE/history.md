## A proof by repetition is held like a trial, and never of a whole check (2027-01-01, S3499)

- **Weighed**: a further attempt after S2453 and S3501, not enough because a proof by repetition is neither a timing nor a replay, and its task no speed-up:
  F536.T01's builder ran `make rust-test` 20 to 26 times in each of five stretches, about 138 of 227 minutes, each run with new text in the test file and so a compile.
  **The cause**: nothing asked for a count and minutes, and the help of `make under-load` itself advised a `make rust-test` at every loop.
- **Taken**: a counted loop of a slow check is refused before it starts; the built test program is repeated by `make under-load`, which takes no call without
  a count and a bound; those repeats add to the 10 minutes, and what would pass them is filed as a task, run after the hand-in.
- **Rejected**: a line on the fix builders' page: few fixes want it, and S3213 took such a line off.
- **Rejected**: every loop of a check: 20 of the 42 loops of four days (62,155 builder Bash calls) follow one check to its end, each asking for its words `goes on`.
- **Rejected**: any loop with a `break` let by, which the plan review found would pass 25 runs of a check, each a compile.
- **Rejected**: seeing a loop inside a Python script: it is told from text badly.
- **Reopens**: a builder found past 10 minutes on repeats of one check that no refusal met, or a refusal of a loop that repeated none.

## A trial left running, waited on by a bare pid (2027-01-01, S3501)

- **Weighed**: a further attempt after S2449, S2453 and S3081, not enough because each knew a wait by the name in its command: S3464 waited 15 minutes on
  its callgrind runs by `tail --pid` with a number, and F534.T12 and S2608 by a pid file and `fuser`; none was counted.
- **Taken**: while a counted call is left in the background and no notice of its end stands in the transcript, every `tail --pid` that runs no slow check
  counts; so does one naming a pid file a counted call wrote, and a timing script started inside `bash -c`.
- **Rejected**: the pid traced to its process: a past wait's process is gone by the time the minutes are added up.
- **Reopens**: a builder found past 10 minutes on a trial waited on in another form, or a refusal of a wait on something that was no trial.

## A build made for a trial, callgrind, and a task's second builder (2026-12-28, S2449)

- **Weighed**: a further attempt after S2365 and S2453, not enough because of what their guard did not see: a program built for a trial by `make rust-test`
  (S2373, 35 minutes), callgrind (S2391, 17), a script an earlier builder wrote, and that builder's own minutes (S2348, 65 over two).
- **Taken**: a `make rust-test` counts while a Cargo.toml of the tree holds an `opt-level` the builder gave it, told from the calls that wrote it and put it back.
- **Taken**: callgrind is held in any task but a measurement, as a replay is: S2391 was typed Lane, and nobody starts callgrind in passing.
- **Taken**: a script in the task's scratch is read where it stands, and the minutes are summed over the task's builders of the last 3 days (a GUESS).
- **Taken**: question 8 names what to do instead: instructions counted, or the debug build of both sides.
- **Rejected**: every `make rust-test` with one test named: it is how a builder works at its own tests.
- **Rejected**: `make builder-checks` counted too: a change of the setting itself could then not hand in.
- **Rejected**: the write of the `opt-level` refused: a change of the build's settings is made so, S2298's among them.
- **Rejected**: the manifest compared with git's: the calls tell it, with no program started.
- **Measurements**: `measurements/2026-12-28/s2449-task-minutes/results.md`.
- **Reopens**: a builder found past 10 minutes on a build for a trial made another way (an environment setting, a second copy of the tree), or a refusal of a test run that was no trial.

## Two times of a step, or three (2026-12-28, S2557)

- **Weighed**: a further attempt after S1546, not enough because a question was missing: it set what a step should take beside what it takes, on
  whatever load there was. The GM's words of that day, 11:50 AM ET, ask for the quiet time in the lists and decisions.
- **Taken**: `three_times_weighed`, here: this decision says what a speed change is judged by, and changing either rule means weighing the other.
- **Taken**: a better step's saving on a busy day is its quiet gap times busy over quiet. The task's line had the bare gap; S2551's own limits show
  that too small, by three times for a compile.
- **Taken**: the gap of the part changed, not of the whole step: with the whole step it caught 1 of 5 past cases, with the part 2, and 3 in part.
- **Taken**: one table, `docs/process/quiet-times.md`, marked by whoever changes a step.
- **Rejected**: an ident of its own: the same rule's other half. `BUILDER_STEP_WEIGHED`: it judges whether a step is added. `MEASURED_MAX_BUILDERS`: how many run.
- **Rejected**: `make settled` calling a time owed once its step's files moved: a day on, each step's crate had 9 to 46 commits, so all would be owed.
- **Rejected**: a refusal in the tooling: which gap a saving draws on is a judgment.
- **Reopens**: a speed-up whose estimate named its gap and still took load for the step's, or a quiet time relied on after its step had changed.

## A small speed-up's sum with no judge (2026-12-28, S2587)

- **Weighed**: a further attempt after S2303, not enough because other: its judge of a small change was the look after landing.
- **Taken**: `sum_judged_by_another` leaves out a small change of no process rule, whose look after landing the GM ended; 5 of its 20 sums judged were
  refused. What was weighed is in `docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/history.md`.
- **Reopens**: a small speed-up whose unjudged sum was later found to be no sum.

## The runs of a measurement's own tool, multiplied beforehand (2026-12-28, S2522)

- **Weighed**: a first attempt at this trouble: S2365, S2453 and S2449 left measurements out of the 10 minutes, and S1546 asked what one run should take, not
  how many there will be. S2455 waited 39 of its 94 minutes on its own tool; of 84 measurements since 2026-12-25, 13 waited over 10.
  A question that multiplies, a refusal at 10 minutes, or question 11's ten times brought down.
- **Taken**: `own_tool_runs_multiplied`, asked in question 2 of `measurements.md` before the work, in place of its half hour; question 3 has the rule of
  what counts stand in the section before the first long run.
- **Taken**: tried on paper on seven past measurements before it was built: caught 4 of 5, stopped 0 of 2 (`docs/process/question-lists/measurements-tried.md`).
- **Taken**: the first run is timed: S1877 guessed "seconds" and was the one missed.
- **Rejected**: a refusal in the tooling: S2365's replay refused two sound measurements for runs that take minutes themselves.
- **Rejected**: question 3 marked `both` in the table: every measurement would then owe a second answer for the few with long runs.
- **Rejected**: question 11 at less than ten times: S2456's tool was some tens of times above and ran 35 s; the number of runs made the wait.
- **Rejected**: an optimized build as the way to make a tool quick: the build is itself a wait, and `trial_not_waited_out` turns it down for trials.
- **Measurements**: `measurements/2026-12-28/s2522-own-tool-minutes/results.md`.
- **Reopens**: measurements past 10 minutes on their own tool in more than 1 of 10, or one whose rule, tried on a short window, was found wrong on the full ones.

## What could go together, asked of the whole run (2026-12-29, S2907)

- **Weighed**: a first attempt: `make rule-history` shows no entry on it. Question 2 asks whether the one step being mended could run beside
  the work. Nothing asked it of the whole run, nor of its turns. The GM, that day: "it should kind of just be a standard part of our analysis".
- **Taken**: question 13 of `speed-ups.md`, and `checklist_answered` has it answered by whoever reports a timed run, task or none: the report
  that lacked it was made in talk, with no task.
- **Taken**: an answer by name, with what each step waits for: a bare "none" looks the same as not having looked.
- **Rejected**: more words in question 1 or 2: each is answered in a sentence or two, and the turns would be lost there.
- **Rejected**: a bar in seconds under which a step is left out: the GM cares less for the 0.3 s than for "what else could be parallelized and isn't".
- **Rejected**: a refusal in the tooling: whether a step must wait is read from what it does.
- **Rejected**: a search for others' practice: the question is the GM's own, and settles no method.
- **Reopens**: a report of a run's time that the GM has to ask this of again, or ten answers in which no step or turn was ever found.

## A tool timed in the unoptimized build looked ten times too slow (2026-12-29, S2995)

- **Weighed**: whether a first run of `make bash-calls` over a day, 57 and 108 processor s in S2471's tree, is to be mended against the 6 it
  should take. Measured by turns on the same transcripts, load 24 to 30: unoptimized 105 and 102 processor s, optimized 26 to 36 in four runs.
- **Taken**: no mend. The build builders run stands 4 to 6 times above, under the ten; the rest is the reading of 1.9 GB and a whole
  `serde_json::Value` built for 1.34 GB of lines, where S2471 had reckoned with 0.5.
- **Rejected**: the leaner parse (`lean::usage_row` of `measure_where`): at most some 15 processor s of a first run (GUESS, not built), and with one index
  for all trees about as much a day.
- **Reopens**: a first run over a day in the shared build at 60 processor s or more, or the index no longer shared.

## A speed-up whose exact counts have settled it is not timed (2026-12-30, S3085)

- **Weighed**: a further attempt after S2307, S2365 and S2453, not enough because the rule was too loose: it forbade a trial where "a count has already
  decided", never said when one has, and question 8 beside it told every change of ten lines or more to be timed. S2457 spent 3.6 minutes on turns and
  S2431 4.1, both to CANNOT TELL, their counts having fallen. S2348 had done the same.
- **Taken**: what "decided" means, on the card and in question 8: instructions and system calls of old and new, with files opened and programs started, at
  least one fallen and none risen. Question 5 plans no runs where that will do, and `make how-sure` says it where it had only asked for more runs.
- **Taken**: both counts, since S1837 turned the count down for a larger change, as it "may add work that its own count does not see".
- **Rejected**: counts of functions called: a stage of the map engine made 38 to 44% fewer and took 0 to 6% less time (question 6).
- **Rejected**: counts for waits, the disk, locks and work side by side: S1650 and S2905 were shown by their times alone.
- **Rejected**: a refusal by the guard that adds up the minutes: whether counts settle a change is read from what they are of.
- **Rejected**: a new limit on the counting itself, which this does not mend. Most of what S2431 waited on was callgrind; the 10 minutes hold that already.
- **Measurements**: read on 2026-12-30 from the closed speed-ups. 19 say CANNOT TELL, 3 of them with both counts fallen (S2348, S2431, S2457). 14 say
  BETTER, one with both (S2345), which would have lost its seconds and not its answer. The minutes are the waits on turns in the two transcripts.
- **Rejected**: a search for others' practice: the rule is the project's own words made plain, and brings no new method.
- **Reopens**: a change handed in `settled by count` and later found slower or no faster, or one timed though both its counts had fallen.

## The answer to question 13 stood where nobody pasting a report would see it (2026-12-30, S3123)

- **Weighed**: a further attempt after S2907, not enough because nothing enforced the rule: 5 reports in a day lay a run out by its steps without
  the answer. Four (06:12, 07:11, 07:50, 17:17) are the short lists of `make ttt` as printed: S2888 had put the answer in the full report, and
  S3043 made that a page and left it off the lists. The fifth (04:39) is a table by hand, and the rule stood on a card and a list that a
  session opens for a task, not for a message.
- **Taken**: the lists of `make ttt` end each task with the answer, by name, and so does the text form that a model reads (S3116), which had the count alone.
- **Taken**: the names of what could have gone together and only the number of the rest there: what each of those waited for is on the page.
- **Taken**: two lines on it in `main-session.md`, which a session has before it as it writes.
- **Rejected**: a refusal of a message that lays out times without it: whether a table tells a run by its steps is read, not matched.
- **Rejected**: the rule narrowed to what `make ttt` prints: a run that is no task, as a promotion, is told by hand.
- **Rejected**: a search for others' practice: where the project's own report puts its own answer settles no method.
- **Reopens**: a list or text of `make ttt` without the answer, or two reports by hand in a day that lack it.

## A script that reads processor seconds is a trial, and the first one begun under load is told it (2026-12-30, S3081, `trial_not_waited_out`)

- **Weighed**: a further attempt after S2365, S2453 and S2449, not enough because the guard knew a Python script by `perf_counter(` alone (a plain bug). **The cause**: the guard tells a trial from its text by a list of forms, and the list was short of the clocks builders read. S2431 waited 16.5 minutes, 7.7 of them unseen.
- **Taken**: `getrusage(` and `os.times(` beside `perf_counter(`; test `a_script_of_processor_seconds_is_a_trial_and_so_is_its_wait`.
- **Taken**: a notice, once, at the first timed trial begun above the cores: `the_first_timed_trial_begun_above_the_cores_is_told_the_load_once`. S2431 timed at a load of 23 to 37 on 22 cores.
- **Rejected**: a refusal under load: processor seconds by turns still tell then (S2365).
- **Rejected**: counting a program fed to `python3 -`: most such are edits, not settled: how many time anything.
- **Reopens**: a builder found past 10 minutes on trials the guard did not see; or a script refused as a trial that timed nothing.

## The short text form of `make ttt` leaves the answer to question 13 out (2026-12-31, S3231, `checklist_answered`)

- **Weighed**: S3123 had put the answer in the text form that a model reads, and its Reopens line names a text without it. The GM, 2026-12-31, of that form: "I
  don't think that it is efficient for you to be reading all of that, at least not by default".
- **Taken**: the short form leaves the names out and says so in its last line, with the `FULL=1` command that has them. The page and `LISTS=1`, which the GM is
  given, keep them: S3123's trouble was a report to the GM without the answer.
- **Reopens**: a report to the GM made from the short form that lacks the answer.

## One limit over many things comes from each one's own sum (2026-12-31, S3459, `should_take_worked_out`)

- **Weighed**: a further attempt after S1546, not enough because a question was missing: question 12 asked for a sum of one step's work, and nothing asked
  it of a limit laid over many. **The cause**: one sum for an average thing answers the question as asked. A flat 5 s was set over some 90 guard suites from a sum for one
  invented suite, and written down as the GM's. They, 2026-12-31: "I did not suggest a 5 second limit, I only suggested that 5 seconds was a lot more reasonable than 20 seconds."
- **Taken**: question 12 of `speed-ups.md`, question 2 of `expected-times.md`, question 4 of `aim.md`, which every plan answers, and the pages of `plan-review` and
  `spec-fidelity` ask for each one's own estimate. One flat figure stands where all do the same work, where it only ends a hang, or where the GM gave it as a limit.
- **Taken**: a figure the GM names in a comparison or as a reaction is quoted with its sentence and called ours.
- **Rejected**: a refusal by a tool: whether two things do the same work is read, not matched.
- **Measurements**: `measurements/2026-12-31/s3459-flat-limits/results.md`: every flat limit, whose it is, and the three of ours that should be per thing (F535, S3470).
- **Reopens**: a flat limit of ours set over unlike things after this date with no estimate of each, or a figure of the GM's in passing written down as their limit.

## A measuring tool that its builder waits on is made quick in the builder's own build, and no limit is laid on measurements (2027-01-01, S3564, `trial_not_waited_out`)

- **Weighed**: a further attempt after S3501 and S2522, not enough because a case was left: measurements are outside the 10 minutes, and 537 T27 to T30 waited 9 to 21 on readings of
  `make step-times`. **The cause**: a builder's own program is unoptimized, and read 14 days of logs in 297 s where the kept one took 62 to 70; nobody had taken it apart.
- **Taken**: the reader's four slow parts mended (`fits`, its own JSON reader, one thread, a look through every run for each call): 92 s with its build and 118 s without, at a load of 41 on 22 cores, the 6,167 kept lines equal.
- **Taken**: `rust/gate/crates/step_times/CLAUDE.md` says to read both sides at once, the kept program as the old one, and to try a rule on 2 days first.
- **Rejected**: this crate compiled at opt-level 2 in test builds: every builder whose change reaches it would wait on that compile, for some four tasks that read with it.
- **Rejected**: the parsed lines kept between readings: parsing was 15 s of 240, and a changed rule is often what is read from a line.
- **Rejected**: the 10 minutes laid on measurements: S2365's replay refused two sound ones.
- **Reopens**: a reading of 14 days by a builder's own build past 3 minutes, or a measurement that waits over 10 minutes on another tool that is quick as we use it.

## An optimized scratch build, and any wait after a detached launch, are trials; a speed-up that measures too is held (2027-01-01, S3602, `trial_not_waited_out`)

- **Weighed**: a further attempt after S3501, not enough because a case was left: S3574 built by `make scratch-build --profile tool` for 58 minutes, S3558 waited on
  `setsid` launches by bare pids and `tail -f /dev/null`, S3575 was typed `Measurement, Speed-up`. **The cause**: the guard knows a trial by a list of forms.
- **Taken**: those forms counted (`an_optimized_scratch_build_is_a_trial`, `a_wait_with_no_name_after_a_detached_launch_is_counted`); a detached launch tells no end, so each wait after it counts.
- **Taken**: `placed/cargo` names an optimized build in its line, and `make pace` adds its time to `optimized-s`, which read 0.0 for S3574.
- **Rejected**: every scratch build: a debug build of both sides is what `trial_not_waited_out` allows, and a toy crate's is no trial.
- **Rejected**: a higher limit, or a hold on a pure measurement: neither was asked, and S2365's replay refused two sound ones.
- **Reopens**: a speed-up's builder past 10 minutes on trials with no refusal, or a refusal of a wait on something that was no trial.
