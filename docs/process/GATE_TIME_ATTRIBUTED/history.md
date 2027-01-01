## Research says which task waits on it (2026-12-25, S1720)

- **Weighed**: a refusal at the start, against a default written into each brief, and against reading the wait from the tasks alone.
- **Taken**: `research_waiter_named`. S1602 found 0.0 blocking minutes booked to research on two days, by default and
  not seen.
- **Rejected**: `none` written where a brief is silent: it is the same false zero, now with a line to vouch for it.
- **Rejected**: the wait read from the tasks for every start: it is what the lane's own starts do, but a session that starts research by
  hand may wait on it with no task saying so.
- **Reopens**: at the look of 2027-01-08, a week of page-session lines of which more than one in ten has no `blocks`, or all say `none` while a task
  that names the research as its wait stood open.

## A total, or its parts (2026-08-15, the migration plan; joined here 2026-12-26, 503 T80)

- **Weighed**: the total alone, which is cheaper, against its phases, against its functions.
- **Taken**: `parts_with_total`. The migration plan gave it to the GM on that date; `F503/rulings-2026-08-15.md` says what is on record.
- **Rejected**: the total alone: the wrong part gets tuned.
- **Reopens**: a phase too coarse to say what to do.

## A crate's line says whether the shared cache served it (2026-12-26, S2005)

- **Weighed**: which of a run's crates the shared compiler cache served, where its counts say only how many: S1506's run 1020049 had 29
  hits and no miss and read as 33 crates and 181 s compiled. The cache's own log, against the order of what a compile prints, against a
  mark the cache's compiler takes away as it runs.
- **Taken**: `units_named` says `served`, by the mark. A cache that has the crate never runs the compiler to compile. The key of a crate does
  not change with the compiler's name (one crate asked by five names, one key; tried 2026-12-26), so what stands in the cache stays good:
  46 of 55 units were served to an empty target directory, and the other 9 were the changed crates, those built on them and the test.
- **Rejected**: the cache's log. With `SCCACHE_LOG` set, to `off` even, its server compiles in place of the wrapper, and the compile is no
  longer cargo's own descendant (12 compiles asked of the server against none, on two crates).
- **Rejected**: the order of a compile's messages, which differs between the two and which nothing promises.
- **Reopens**: a new version of the cache; or a `shared-build` line whose `hits` differ from the served crates of its run's `build` lines.

## A compiler token's wait is a wait under any slot directory (2026-12-26, S1259)

- **Weighed**: which `slot-wait` lines a measurement's own scratch slot directory marks `scratch`, and so keeps out of the waits: every one,
  as since 451 T426, or those for its slots alone. Since 497 T54 the tokens are the machine's under any directory.
- **Taken**: the slots' alone, for `compile_by_crate`: a wait for a token is a real wait on the machine and is taken off the compile. No
  line had been booked wrong yet: none of the event logs written to since 2026-12-24 holds a marked one (read 2026-12-26).
- **Rejected**: the readers telling the two apart by the token line's `ticket`: each of them would have to, where one writer knows.
- **Reopens**: a `slot-wait` line that holds both `ticket` and `scratch`.

## A close-out's working minutes read from the transcripts (2026-12-26, S1452)

- **Weighed**: a further attempt after 133 T32 and 516 T27, not enough because the one asks that a time be computed and the other that a
  `measure` report say its kind: a close-out's trial line gave a time truly computed, the clock from the brief to now, under the name of
  working minutes (524 T56 read 536), and a script's prompt wrote it, which is no such report.
- **Taken**: `clock_read` and `blocking_told_apart` as they read. `make spent TASK=` computes the working minutes, and the close-out's
  figures give them and the elapsed ones each by its name. A silence over 10 minutes is a wait (GUESS: the longest a foreground command runs).
- **Rejected**: the word "elapsed" alone: the trials' minutes are read beside a decision's size, and hours in which nobody worked say
  nothing of that.
- **Reopens**: a trial line whose working minutes are its elapsed ones though its run stood waiting.

## The list for task handling tells the kinds apart (2026-12-27, 530 T16)

- **Weighed**: a further attempt after 516 T08, 516 T27 and S1452, not enough because a question was missing: they hold a builder's steps,
  the reports and a close-out's figures to it. The lists for a check and a speed-up ask whether the work waits, and question 3 of the one
  for task handling asked a step's minutes alone (RN-243).
- **Taken**: the words in that question; `blocking_told_apart` stands as it was.
- **Rejected**: a question of its own: it is the same look at the same figure.
- **Reopens**: a step of task handling cut or kept on minutes that nobody had said the work waits on.

## The list for task handling points to the question for a speed-up (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T16, not enough because a question was missing: it wrote out in question 3 of the list for task handling the words
  and the case that question 2 of the list for a speed-up already held.
- **Taken**: question 3 still asks whether the work waits, and points to the other for how the kinds are told apart. `blocking_told_apart`
  stands as it was. The pointer to RN-243 stands at the speed-up list alone.
- **Rejected**: the words taken out whole: a task on task handling alone is never asked the other list.
- **Reopens**: an answer to question 3 that gives minutes and does not say whether the work waits on them.

## A suspend is told in the line it falls in (2026-12-27, S2204)

- **Weighed**: a first attempt. A test build's line said 2,797 s and nothing compiled; the sampler, which writes every 10 s, has no line from
  19:40:29Z to 20:27:13Z that day, and no other tool wrote one: the machine was suspended. So: a limit on a build with no output, a record
  of suspends by the sampler, or the seconds written in the step's own line.
- **Rejected**: the limit: nothing hung, and the build had worked for a few seconds.
- **Rejected**: the sampler's record: each reader would have to join it to the lines, and the sampler can be off.
- **Taken**: `suspend_told`. The readers' minutes still count the suspend, which S2241 is to mend.
- **Reopens**: a step's line over 5 minutes across a gap in the sampler's record, with no `asleep`.

## A finished task's blocking is told apart by the tool (2026-12-28, S2285)

- **Weighed**: a further attempt after 516 T27, not enough because nothing did it: that rule had each report say which of its figures the work
  waits on, and left it to a session to work out what held one task up. The GM, 2026-12-28: "does this breakdown actually distinguish overlapping and
  non-blocking stuff from blocking stuff? ... at the tooling level, so that that's not something that you have to remember?" So: a short
  table cut from `make task-time`'s page; the same worked out again from transcripts when asked; or the rows logged as a task finishes.
- **Taken**: `blocking_told_apart` has a finished task's rows logged with its other figures (`held`), and `make task-time-turns-and-tokens` print
  them: for the median task first, for one by `T=`. Tasks are ranked there by the minutes that held them up, idle time left out.
- **Rejected**: `make task-time`'s page: it takes minutes to make and books a check by its make target, not its steps. The transcripts read
  again: that report reads the log alone (`TASK_USAGE_LOGGED.reported_from_log_alone`), and transcripts are deleted.
- **Rejected**: the older lines written again, as in S2209: a task logged before this says so in its table.
- **Reopens**: a task's table whose largest row does not say what was waited for: two make targets in one row, or no step recorded.

## A check's time around make has its steps (2026-12-28, S2293)

- **Weighed**: a further attempt after S2285, not enough because it had a check's time told by its steps and `last-run.sh`, which holds a builder's
  check, wrote none. So: steps of its own; or its time left under `no step recorded`.
- **Taken**: `parts_with_total`: a run's `run-start`, from the call to make, and `run-keep`, from make's end to the answer. Of the 14 calls from
  04:00Z to 06:21Z on 2026-12-28 that began with `make builder-checks` and had a step, each had 2 to 15 s before the first.
- **Rejected**: the lines written by the call: each builder would wait for a launcher's start. The run's own process writes them once it has
  answered.
- **Rejected**: steps for what `l7r-rust` does at its two ends: S2286 names those, in the same files.
- **Reopens**: a finished task's table whose largest row is a check's `no step recorded`, once S2286 has landed.

## A hand-in's time past its `end` has its line and its row (2026-12-28, S2403)

- **Weighed**: a further attempt after S2293, not enough because it gave steps to a check alone. A hand-in took 8.8 s at the median past its `end`
  line over 186 hand-ins of 2026-12-28 with no step, and `make task-time` left out every line written there, `lane-start` too.
- **Taken**: `parts_with_total`: the step `usage`, the writing of the usage log's line, and a row in `make task-time` for each step past
  the `end`, known by its run and no part of the hand-in whole.
- **Rejected**: more taken out of that stretch. S2351 had done it: it reached `develop` at 12:05Z and the shared tools at 12:34Z, and the first three
  hand-ins on that build took 0.01 to 0.02 s. The 11 s measured after 10:18Z, when it was only handed in, were the old build's.
- **Reopens**: a second or more at the median past a hand-in's `end` that neither `usage` nor `lane-start` holds.

## One command prints the builders' table (2026-12-29, S1274)

- **Weighed**: a further attempt after 451 T08, 451 T522 and S135, not enough because they book compile time to its run and list it, and
  count no requests: the GM's table of 2026-12-23 (RN-249, RN-250), which sets them and the crates a change calls for beside the runs, stood in no report.
- **Taken**: `compile_by_crate`: `make builders-table`, a row a task. A request is one `run` of a check. A crate is expected where the task's
  commit changed it or one it builds on, and it was not built since in that hold, read from the compile lines' own `units`.
- **Rejected**: the edits read from transcripts, as that day's scripts had them: they missed a file written by a script, and gave a range.
- **Reopens**: a compile line that names no `units` on a green run, or a check whose repeated call writes lines under a `run` of its own.

## A step cut off leaves its line, and three commands have steps (2026-12-29, S2893)

- **Weighed**: a further attempt after S2293, not enough because it gave steps to the checks and the hand-in alone, each written at its end. A stopped
  compile of some 3 min left none (532 T22), and 1,270 runs of `make decide` gave a start and an end. So: a line at each step's start too, paired by
  the readers; or the open steps held by the process and written as it is stopped.
- **Taken**: `parts_with_total`: a build, test, check, lint, coverage run or slot wait stopped by INT or TERM writes its line, `cut` true, its code the
  signal's, and no reader of red lines takes it for a red. `make decide`, `make split-count` and `make task-add` write each step from make's start on.
  A check's own reading has a line from 0.2 s, where it was 1 s.
- **Rejected**: a line at each start: twice the lines, and every reader has to pair them.
- **Rejected**: here, the gaps still in `make builder-checks` and `make builder-done`, a KILL, and a hand-in or landing cut off: S2915.
- **Reopens**: a stopped run whose report has a minute that no line names, S2915 landed.

## A stretch no line covers is named by the step beside it, by the reader (2026-12-29, S2940)

- **Weighed**: a further attempt after S2915, not enough because it named two stretches of a hand-in and left those of a check. So: a line for
  each stretch, written by the run; or the name given where the lines are read.
- **Taken**: `parts_with_total`: a task's `held` rows say `make <target>: after <step>`, or `before` its first, past a hand-in's `end` too. Of
  1,768 min of checks, compiles, tests and makes on 2026-12-29, 279 had stood under `no step recorded`.
- **Rejected**: more lines from the run: every builder pays for each, the next change of the recipe leaves a new stretch, and the time from the
  call to the run's first line and past its last is outside the run.
- **Rejected**: the stretches made shorter: S2905 took out most of S2751's the same day, and the rows now say where the rest is.
- **Reopens**: a row `after <step>` among a median task's five largest whose place in the code its name does not tell.

## A hand-in or landing cut off leaves its line, and a KILL is said by its sender (2026-12-29, S2915)

- **Weighed**: a further attempt after S2893, not enough because it held the steps of the checks and three commands alone. So: each step of a
  hand-in and a landing opened by name where it begins; or one step held open after each line written.
- **Taken**: `parts_with_total`: the one held step, at the one place their lines are written: INT or TERM writes `after-<step>`, `cut`.
  `last-run.sh` writes `killed`, code 137, `cut`, before its KILL. A hand-in writes `found:make` and `ready:kept`.
- **Rejected**: each step opened by name: every step's site changed, for a name the last line already gives.
- **Rejected**: here, the stretches inside `make builder-checks` and past a hand-in's `end`: S2940.
- **Reopens**: a stopped hand-in or landing with a minute that no line names, S2915 landed.

## The steps of a walked command are told by whichever program answers it (2026-12-29, S2789)

- **Weighed**: a further attempt after S2893, not enough because of a plain bug: the steps were told by the `main` that the small programs share, and
  `karo-gate`, develop's kept build that answers nearly every such command, has one of its own. 85 runs of `make decide` left no step line (measured
  2026-12-29, 18:50Z to 20:56Z, the event log).
- **Taken**: `parts_with_total`: the steps are told from `cli_os`, which both come through, and a test holds it there.
- **Rejected**: the same call put into the second `main` too: a third program would lack it again.
- **Reopens**: a day's runs of `make decide`, `make split-count` or `make task-add` with no step line.

## Every command is told by a line, not those on a list (2026-12-30, S3102)

- **Weighed**: a further attempt after S2789, S2915 and S2893, not enough because each gave steps to the commands someone had put on a list, so
  `make task-time`, `make how-sure`, `make wait-reply` and the rest wrote nothing.
- **Taken**: `parts_with_total`: a command with no steps of its own writes one line, `run`; `task-time`, `test-starts` and `plan-section` write their steps.
  `last-run.sh` holds the file of the launcher's spans for each check but `make builder-checks`, and tells make's start from its first.
  A reading of a check has a line from 0.05 s, `make builder-checks` still from 0.2 s.
- **Rejected**: a line for a program that a test or another program starts: its seconds are the starter's, and a test run starts hundreds.
- **Reopens**: a `make` of ours in a day's transcripts that ran over a second and has no line.

## A command that another program asked for begins where it was asked (2026-12-31, 537 T10, `blocking_told_apart`)

- **Weighed**: a further attempt after S2893 and S3102, not enough because a plain bug: both took a command's start from the outermost make above
  it, and the coordinator's watchdog files tasks under a make that has run for hours. **The cause**: the make that stands above a command was
  taken for the one that asked for it.
- **Taken**: `asked_from` climbs past shells, makes and the command's own programs alone, for every command with steps. `make watchdog` writes
  no `run` line, as `make lane` writes none. The rule stands as it was.
- **Rejected**: long starts left out by each report: the log would stay wrong, and a start that is truly slow would go unseen.
- **Rejected**: the lines already written mended: they age out of the reports' windows.
- **Measurements**: `measurements/2026-12-31/537-t10-filing-starts/results.md`.
- **Reopens**: a `:start` line of minutes whose command was asked for seconds before its end.

## A suite's line and a test program's line name their three slowest (2026-12-31, S3366, `parts_with_total`)

- **Weighed**: a first attempt at this trouble: `make promotion-report` (S3354) told a suite or a crate's tests as one figure. **The cause**: a
  suite's case times were kept nowhere, and a crate's were said only where a program ran past its bound (`alive::slowest`).
- **Taken**: `slowest` on the step's line, three of them with their seconds. A suite's cases are timed by when each line of its log came, read
  beside it, so no suite keeps a clock of its own; the suites that were silent on a pass now say each one. A suite dealt into parts shows its output at
  the end, so `parts.sh` times its cases.
- **Rejected**: the suite's output through a pipe that stamps it: a process the suite leaves running holds the pipe open, and the runner would wait on it.
- **Rejected**: the times of a crate run through `cargo test`: libtest gives them only under `RUSTC_BOOTSTRAP`, which cargo would compile the crate anew for.
- **Measurements**: `measurements/2026-12-31/s3366-slowest-cases/results.md`.
- **Taken**: of the notes judged again (S3651): Answers RN-193 with `parts_with_total`.
- **Reopens**: a slow suite whose three named cases are a small part of its time.

## The small steps around a check's compiles and tests are a kind of their own (2027-01-01, F538.T23, `parts_with_total`)

- **Weighed**: a further attempt after S2893, S2940 and S3102, not enough because a case was left: each gave the steps lines or names, and `make
  task-time` and `make where-time` still booked them to no kind, so 14.6 of a coverage trial's 58.8 minutes stood as unknown. **The cause**: the one
  table of kinds (`category`) is a list, and a step added to the log is not put on it.
- **Taken**: `the checks' own steps`, for the steps a check makes to start, read its tree and end, under a check's or a test's target alone. Reading a crate's
  coverage report writes `cover-read`, since 1.5 minutes after the tests were on no line, where the code reads the reports. `rust-recheck` stands in the tests' row.
- **Rejected**: a kind for each step: `make ttt` tells each by its name already, and a column of seconds each would hide the total that matters.
- **Rejected**: a line for the other gaps: no one thing fills them, and every builder would pay for it (S2940).
- **Measurements**: `specs/open/features/538-coverage-overhaul/measurements/2026-12-31/t23-unnamed-minutes/results.md`.
- **Reopens**: over 8% of the checks' time of no kind by that folder's `unnamed.py`.
