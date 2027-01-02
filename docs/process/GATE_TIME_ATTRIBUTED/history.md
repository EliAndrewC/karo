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

## A library put out for use has its unit by the second file cargo lists (2027-01-01, S3663, `units_named`)

- **Weighed**: a further attempt after S1590, not enough because a plain bug: 2,068 of a day's 22,512 libraries had no unit and no time, so the
  needed and needless compiles of `make ttt` and `make promotion-report` passed them by. **The cause**: `Print::of` read the first of a message's
  files alone; of a library that the call asks for by name that is `debug/liba.rlib`, with no hash, and it was looked for as a program.
- **Taken**: the hash from any file the message lists: cargo names the metadata under `deps` beside it, hash and all.
- **Rejected**: the newest fingerprint of the library's kind, as a program's is found: two builds with other features stand side by side, and the
  message says which was made.
- **Rejected**: the lines already written mended: they hold no time, and they age out of the reports' windows.
- **Measurements**: `measurements/2027-01-01/s3663-uplifted-libraries/results.md`.
- **Reopens**: over 5% of a day's libraries with no unit by that folder's `units.py`, as where a new cargo lists the one file alone.

## A task's size is kept with its hand-in and stands beside its time (2027-01-01, S1270)

- **Weighed**: a further attempt after S1274, not enough because it left the trouble: `make builders-table` counts the crates a change calls to compile, and no report
  counts the files and crates it changed; and after 477 T203, not enough because it mended when a task counts as landed, and its size was
  still read on `main` alone, which lacks a task ticked on `develop`.
- **Taken**: `size_beside_time`: the size written on the `done` line of `make builder-done`, read by `make task-time`, which also lists the tasks
  handed in and not landed with their minutes; the files beside the lines in `make ttt`.
- **Rejected**: the kept line taken for the whole size where a commit that is no hand-in names the task too: 39 of 1,303 tasks since
  2026-12-27 have one, by the plan review's count. Those are read from git.
- **Rejected**: a file of its own for the sizes: the hand-in has one line already.
- **Reopens**: a task's size found wrong, or a ratio of time to size asked for.

## A task's size stands beside its time in `make task-time-turns-and-tokens` and `make spent TASK=` too (2027-01-02, S3775, `size_beside_time`)

- **Weighed**: a further attempt after S1270, not enough because a case was left: it put the size in three reports, and two more with a
  figure of time for each task had none. **The cause**: each report reads its own sources, and none of them asked for the size.
- **Taken**: one reader for a report that has read no hand-in (`sized::of_rows`), which gives the figures of `make task-time`: S3350 has 909 /
  479 lines in both. The usage report is handed it, its crate not being built on that one; the cells are one function, `Size::cells`, for
  `make builders-table` too. A count under the table says how many tasks' changes have no size found: 0 of 414 on 2027-01-02.
- **Taken**: the time it adds, about 12 s over a day (the step `task-time:sizes` of `make task-time`, the same read, at a load near 38), most of it git's
  diffs of the commits whose hand-ins kept no size; it falls as hand-ins keep theirs.
- **Taken**: a row of several tasks has the size of all their commits together, since tasks worked on together are often committed apart: the
  plan review found the first task's lines fewer than the whole in 16 of 17 such rows since 2026-11-01.
- **Rejected**: the size written on the usage log's lines: it would be kept twice, and the lines already written would lack it.
- **Rejected**: a size for a batch's fix-up: no record says which of its lines are whose task's.
- **Reopens**: a task's size that differs between two reports, or the report slowed by it once the hand-ins keep their sizes.

## A task's size stands beside its time in `make where-time` and `make feature-report` too, and its reader below every report of time (2027-01-02, S3785, `size_beside_time`)

- **Weighed**: a further attempt after S3775, not enough because left by plan: it named these two as left, their crate standing below the
  reader's. **The cause**: each report reads its own sources, and the critical path's, the event log, has no size.
- **Taken**: the reader (`sized.rs`) moved into `karo_gate_measure_where`, which holds what the reports of time share, so that any of them may ask it.
  S3350 has 909 / 479 lines here as in the others; 8 of 261 rows of tasks had no size on 2027-01-02.
- **Taken**: git asked from 30 days before the window: a task mended in it that was handed in before would else be told by the mend's lines
  alone, as the plan review found. The older commits cost little: 369 to diff in place of 331, about 5 s either way, and 0.7 s more of subjects.
- **Rejected**: the reader handed in, as to the usage report: the hand-in that closes a feature writes its `report.md` from a crate that is
  not built on the reader's old one either, so the report that is kept would have had no size.
- **Rejected**: a sum of the sizes in the row `all`: rows that share a commit each have all its lines.
- **Reopens**: a task's size that differs between two reports, or these two slowed by it once the hand-ins keep their sizes.

## A landing that was taken out and handed in again counts once in its task's size (2027-01-02, S3795, `size_beside_time`)

- **Weighed**: a further attempt after S3785, not enough because a case was left: S1059 with S2134 read 984 / 687 lines, each of the two landed,
  taken out and put back whole by a repair. **The cause**: a size adds up every commit that names the task, and nothing asked which still stand.
- **Taken**: one reader of the reverts (`karo_gate_core`'s `measure/taken_out.rs`), asked by every report that adds up commits, `make ttt` and
  `make pace` with them as the reviews found, and by the hand-in that keeps a size. The two read 465 / 342, their repairs' own lines; 29 of the week's 1,999 rows changed, and each still has a size.
- **Taken**: a commit taken out is kept where no other of its task's stands but its filing, so that work which came back under no name has a size.
- **Taken**: a subject that opens `S1610, S2093 repair ...` names its tasks; the comma had hidden that repair.
- **Rejected**: two commits of near the same files taken as one: a repair often differs from what it puts back, and a later piece may not.
- **Rejected**: the lane's log read for the reverts: git's history holds them already, the older ones too.
- **Measurements**: `measurements/2027-01-02/s3795-taken-out/results.md`.
- **Reopens**: a revert in words that `taken_out.rs` does not read, or a task's size smaller than the change that stands.

## Every report of sizes looks for a task's commits from 30 days before its stretch, so a task repaired in it is told whole (2027-01-02, S3803, `size_beside_time`)

- **Weighed**: a further attempt after S3785, not enough because a case was left: it reached back 30 days in its own two reports alone.
  S1839 over the hours of its second change (2026-12-30T05:00Z to 08:00Z) read 227 / 106 lines in `make task-time-turns-and-tokens`, its
  hand-in of 2026-12-26 missing; the whole is 593 / 301. **The cause**: each report chose for itself how far back to look.
- **Taken**: one reach, `BACK_S` in `karo_gate_core`'s `measure/sized.rs`, taken by `make task-time`, `make task-time-turns-and-tokens`,
  `make ttt`, which had the fault too, `make where-time` and `make feature-report`. Of 6,722 tasks in all of history no two code commits stood
  over 10.9 days apart, and 10 tasks' stood over two.
- **Taken**: the usage report's two days stay for its log's lines, where a task opened again is told by what came since.
- **Rejected**: a hand-in's commit added back from the pool's log, whatever its age: a commit that is no hand-in would still be missed, and no task needs over 30 days.
- **Rejected**: the same reach in `make busy-spend`'s lines an hour, and in `make format-repeats`: they count what was done in a stretch, not a task's size.
- **Reopens**: a task repaired over 30 days after its hand-in, or a task's size that differs between two reports of one stretch.
