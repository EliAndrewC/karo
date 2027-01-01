## The look takes in a second way to do one thing, in any process (2027-01-01, S3657, `standing_things_looked_at`)

- **Weighed**: a further attempt after S3625, not enough because a case was left: question 1 of `task-handling.md` asks for a second way only of work on how tasks are handled. The GM's rule of RN-239 is that
  of a right way and a bugged one the bugged one goes, and the note asks it of every process. **The cause** of its case: named work stood in a private file beside the real list.
- **Taken**: one more thing for the look to list: who uses each way, and why it was easier. Answers RN-239 with `standing_things_looked_at`.
- **Rejected**: the question put in every list: each change to our process would answer it, though most add no second way. What already stands is where one hides.
- **Reopens**: a second way found by the GM first, or one that came in with a change between two looks and cost something.

## The page of expected times says at what power cap and speed each of its rates holds (2027-01-01, S3609, `time_judged_with_load`)

- **Weighed**: a further attempt after S3520, not enough because a case was left: it took the speed out of a run's time, and `expected-times.md`,
  which the expected times come from, said no speed. **The cause**: a time depends on how fast the processor runs, and a rate was written without it.
- **Taken**: one table on `expected-times.md`, and a sentence to the `step-estimate` agent: estimates at 25 W, about 1.35 GHz; the timed rows of
  `expected-rates.tsv` at the 17.5 W, 0.55 GHz they were taken at.
- **Rejected**: a field on each row of `.settings/step-estimates.json`: no row was timed, so 350 rows would repeat one sentence.
- **Rejected**: the suite rates scaled by the speed here: S2330 found half of a speed's effect or more may stay in a time, so they are timed again (S3610).
- **Reopens**: a daily look that calls a step slow whose time was taken under a lower cap.

## The guard suites' case rates are the ones timed at a 25 W cap (2027-01-01, S3610, `time_judged_with_load`)

- **Weighed**: a further attempt after S3609, left by plan: it said the speed of each rate and left the timing to S3610. **The cause**: a rate
  taken under a low power cap stays in the table until it is timed again.
- **Taken**: the five timed rows of `expected-rates.tsv` timed again at 25.0 W, 1.40 GHz, load 35: 2.6 to 4.4 times lower, so 72 of 96 suites are past their bar where 62 were.
- **Rejected**: the old rates divided by 2.5: S2330 found half of a speed's effect or more may stay in a time.
- **Rejected**: the launcher's GUESS replaced by its reading of 0.059: it is no timed row, and was left.
- **Measurements**: `../HOOK_SUITES_RUN_BY_CHANGE/measurements/2027-01-01/s3610-rates/results.md`.
- **Reopens**: a suite within its cases' needs on a quiet machine that the table still calls past its bar.

## The speed is taken out of a step's time only where the step mostly computes (2027-01-01, S3607, `time_judged_with_load`)

- **Weighed**: a further attempt after S3520, not enough because the rule was too loose: it took the speed out of every step's time, whatever
  the step waited for. **The cause**: a slow processor lengthens what is computed, and a wait for the disk, a model or a lock not.
- **Taken**: a step's kind by its own logged processor seconds of the day over its time without the wait for a processor: half or more computes, less waits, none logged is
  unknown. Of 74 steps that log them, 67 stood at 0.7 or more, 4 under 0.1 and 3 between. Git's steps compute: 1.58 to 2.28 times as long at the low cap.
- **Taken**: a flag of unknown kind in low-cap hours says so, its time being put right by the wait alone, and the daily review's reader looks in the code.
- **Rejected**: the speed taken out by the share computed: with 3 of 74 steps between 0.1 and 0.7 it gives nearly the same as the line, and moves a step's figure with its share each day.
- **Rejected**: the kind by the clock seconds as logged: a stall shrinks the share, so a step that computes would read as one that waits on a busy day.
- **Rejected**: the two spans of `compared` and the looks by kind: a figure there names no step, and two caps 1.1 apart are not compared anyway.
- **Measurements**: `measurements/2027-01-01/s3607-who-goes-by-the-speed/results.md`.
- **Reopens**: a fifth of the steps told as computing not going by the speed, or steps often told of two kinds on two days.

## The look takes in limits once lowered, numbers fixed in the code and lines never read (2027-01-01, S3622, `standing_things_looked_at`)

- **Weighed**: a further attempt after S2166, S3370 and S3427, not enough because a case was left: the look passed over a structural decision whose alternatives are priced
  (RN-027), a number still fixed in the code (RN-222) and a limit lowered for strain and never raised (RN-197, RN-241, RN-255). **The cause**: its kinds were
  taken from what eight notes had left, and these rests were ruled on later.
- **Taken**: three more things to list, in the same look. The GM asked for the first two and for the count's part: that a structural choice can be reviewed and measured, that settings changed with
  no task are "a generalized part of its whole thing", and that in the long run the reviewer handles the builder count. Answers RN-027 with `standing_things_looked_at`. Answers RN-197
  with `standing_things_looked_at`. Answers RN-222 with `standing_things_looked_at`. Answers RN-241 with `standing_things_looked_at`. Answers RN-255 with `standing_things_looked_at`.
- **Taken**: two of the lists looked at now. Where a builder's tree starts is past its line, filed as S3640; no limit stands low for strain alone.
- **Rejected**: a question of the daily review: it reads what a day's steps took, and these change by the month.
- **Measurements**: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s3622-limits-lowered/results.md`.
- **Reopens**: a limit, a fixed number or a structural choice found by hand to be out of date after a look had passed it.

## Three reports of times say near their top at what speed, temperature and power cap the processor ran (2027-01-01, S3608, `time_judged_with_load`)

- **Weighed**: a further attempt after S3520, not enough because a case was left: the tools that judge a time had the speed and the cap, and the
  reports that are read had GHz by the task in `make ttt` or nothing. **The cause**: a time depends on how fast the processor may run, and a report gave it without that.
- **Taken**: one reading, `machine_load/processor.rs`, for `make ttt`, `make promotion-report` and the daily review's page: speed, temperature, cap, the hours at
  20 W or less, and rows of like hours where the cap moved 1.1 times or the speed 1.21, the square of it.
- **Taken**: every sampled hour counts, idle ones too: the line says what the machine was, and judges nothing. The rows show an hour that differs.
- **Rejected**: only the hours in which steps ran, as S3210 has it for what judges by the load: the GM asked what the machine was over the report's hours.
- **Rejected**: the temperature alone: it stood at 81 to 82 C under both caps of S3486.
- **Rejected**: a row for every hour: on a day that moved little it is 24 lines that say one thing.
- **Reopens**: a report whose slow hours a reader had to lay beside `make sampler-report` by hand.

## The look takes in faults left in reports, and the kinds of new task (2027-01-01, S3649, `standing_things_looked_at`)

- **Weighed**: a further attempt after S3622, not enough because a case was left: what the notes on the count of tasks asked was ruled on later. **The cause**: the look's kinds
  come from the notes, and each batch of rulings brings its own.
- **Taken**: two more things to list. The GM said the reviewer "might need to periodically assess the categories for itself". Answers RN-076 with `standing_things_looked_at`. Answers RN-110
  with `standing_things_looked_at`. And nobody looked for a fault told in a report and never filed: 2 in 392 parts left in three days. Answers RN-067 with `standing_things_looked_at`.
- **Rejected**: a question of the daily checklist: its agent sees the figures of `make task-origins` alone, and the kinds change by the month.
- **Rejected**: a hand-in refused where a part left names no task: 42 of the 44 such parts were no fault.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3649-five-notes/results.md`.
- **Reopens**: a look that finds over 1 in 20 of the parts left to be faults with no task (a GUESS): then the hand-in asks it.

## The look takes in what each review finds (2027-01-01, S3650, `standing_things_looked_at`)

- **Weighed**: a further attempt after S3649, not enough because a case was left: what the notes on the reviews asked was ruled on by another task. **The cause**: the look's kinds come from the notes, and
  each batch of rulings brings its own.
- **Taken**: one more thing to list, its count and its bars standing with `PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds`. Answers RN-048 with `standing_things_looked_at`.
  Answers RN-212 with `standing_things_looked_at`. And each process change is looked at with a line to its figures. Answers RN-206 with `process_change_looked_at`.
- **Rejected**: a question of the daily review: the GM's bars need more runs of a sort of work than a day brings.
- **Measurements**: `docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2027-01-01/s3650-finds-by-class/results.md`.
- **Reopens**: two looks running whose count moves no review.

## Every step that computes says its processor seconds, a command's whole run and a guard among them (2027-01-01, S3638, `time_judged_with_load`)

- **Weighed**: a further attempt after S3607, not enough because left by plan: it takes the speed out only of a step told as computing, and 41 of its 115
  steps told nothing. **The cause**: a step that begins before the program that tells of it, or in a shell, had nobody to read its processor time at its start.
- **Taken**: a start above the program counts what each process between has spent till then (`karo_os::cpu::began_by`), and a shell reads its own `/proc` entry
  (`scripts/hooks/lib/cpu-spent.sh`), no program started.
- **Taken**: the guards' counts keep the processor seconds too, in a folder of their own, since guards of older trees write the shorter record still.
- **Rejected**: `measure event-log phase`'s `--cpu` for the shell's spans: a list by place, it needs a figure for every span before one that has it; the word stands on its own span.
- **Rejected**: the seconds of a wait for a build slot: the process's count holds what a build beside it used.
- **Measurements**: `measurements/2027-01-01/s3638-steps-with-no-processor-time/results.md`.
- **Reopens**: ten steps or more with runs enough and none logged, or a run that says more seconds than the machine's cores have.

## The report on validations says near its top at what speed, temperature and power cap the processor ran (2027-01-01, S3642, `time_judged_with_load`)

- **Weighed**: a further attempt after S3608, not enough because a case was left: it gave the line to three reports of times and filed this fourth. **The cause**: a time
  depends on how fast the processor may run, and the report gave it without that.
- **Taken**: S3608's reading over what the report covers: the stretch, or the hours of the batch or practice run asked by name; a batch still under way is read until now. A
  practice run told inside a stretch says its own hours too.
- **Taken**: the line's words once, in `.settings/report-parts.*`, for this report and the one on promotions.
- **Rejected**: a line for each batch of a stretch: the rows of hours show where the cap moved, and a batch asked by its name says its own.
- **Reopens**: a batch told slow in a stretch whose cap moved, where the reader had to ask for the batch by name to see it.

## Promotion's checks and a session's make calls say their processor seconds (2027-01-01, S3658, `time_judged_with_load`)

- **Weighed**: a further attempt after S3638, not enough because left by plan: it mended the `Phase` lines and the guards. **The cause**: two sources of
  `make step-times` are no such line, the lane's log and a session's calls, and nobody had read the seconds of either.
- **Taken**: each check's entry in a `run` line says what its own `make` and all under it spent, read as that child is waited for (`karo_os::cpu::waited`).
  The whole run is the sum of its checks.
- **Taken**: a call takes the seconds of its command's own `run` line, where that fills 0.8 of the call (GUESS). Of 9,134 calls of two days 1,805 are filled so; the
  rest stay of unknown kind.
- **Rejected**: the process's own count, as the steps have it: promotion's long checks run at once, and each would be given the others'.
- **Rejected**: a call given the seconds of however small a run: a call does other work too, and by a part of its seconds one that computes is told as one that waits.
- **Measurements**: `measurements/2027-01-01/s3658-lane-and-calls/results.md`.
- **Reopens**: a check that says more seconds than the machine's cores have, or one told as waiting that computes.

## The rows of a Stop, a prompt and a Stop's guards say their processor seconds (2027-01-01, S3679, `time_judged_with_load`)

- **Weighed**: a further attempt after S3638, not enough because left by plan: it gave the guards' counts the seconds and left the rows of `stop-timing.tsv`, as S3658 did.
  **The cause**: each guard's seconds were read and then dropped before its row was written, so nobody had them for a whole Stop.
- **Taken**: a last column, the processor seconds. A whole's are its guards' added up, as its time is. Last, since guards of older trees write the row without it for a while and
  other readers go by the place of the columns before it.
- **Taken**: a guard's own parts say theirs too, read where each is timed, so that a row means one thing whatever it is of.
- **Rejected**: a file of its own, as the guards' counts have: theirs are records of a fixed length, and a row's end is its line's.
- **Measurements**: `measurements/2027-01-01/s3679-hook-rows/results.md`.
- **Reopens**: a row that says more seconds than the machine's cores have, or a Stop guard told as waiting that computes.

## The look takes in every limit, each tightening, the next builder count and the usual practice (2027-01-01, S3656, `standing_things_looked_at`)

- **Weighed**: a further attempt after S3622, not enough because the rule was too loose: it read four settings, and of those only the ones not as high since; it named no next builder count,
  and held no structural decision against the usual practice. **The cause**: its words were fitted to what the limits showed that day, and not to what the notes asked.
- **Taken**: the four, in the same look. The GM said that raising the count is "something that the process reviewer should handle", and that they want no choice of this kind without "thinking about whether we are following the
  idiomatic best practices". Answers RN-027 with `standing_things_looked_at`. Answers RN-197 with `standing_things_looked_at`. Answers RN-241 with `standing_things_looked_at`. Answers RN-255
  with `standing_things_looked_at`.
- **Taken**: all four looked at once: no limit stands tightened on a proxy, one of 13 tightenings since 2026-12-24 followed a kill and its cause was mended, and the builder count stays at 8 until its trial is read at one power cap.
- **Rejected**: every count, cap and bar of the decisions read for tasks landed: of 322, most bound a text, a wait or a file, which tasks landed do not judge.
- **Rejected**: the sampler's own steps read for a bug: a rule takes them and gives them back, and nobody chose them.
- **Rejected**: a daily look at the builder count: a trial of it takes days, and the trial's own look comes after hours (`SETTING_CHANGED_WITHOUT_TASK.trial_looked_at`).
- **Measurements**: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/standalone-s3656-every-limit/results.md`.
- **Reopens**: a limit that the GM finds too tight, or a count they have to ask to be raised, after a look had passed it.

## A listing of guard firings gives its count where nothing fired (2027-01-01, S3690, `process_change_looked_at`)

- **Weighed**: a further attempt after S3241 and S3247, not enough because left by plan: S3247 gave three looks' commands a `COUNT=`, and left the tool's own words to this task. **The cause**: `guard-log` said none in
  words of its own, which the pattern `([0-9]+) firing` does not match, so a wanted 0 went to an agent as no number.
- **Taken**: every listing closes with `<n> firing(s)`, an empty one with `0 firing(s)`. All 4 live looks that list with no `COUNT=` are reached.
- **Rejected**: the old words kept above the count: nothing reads them, and the count says the same.
- **Reopens**: a look at a `guard-log` figure that is `unread` though the command ran.

## A crate's lint and the reading of its coverage report say their processor seconds (2027-01-01, S3670, `time_judged_with_load`)

- **Weighed**: a further attempt after S3638, not enough because left by plan: it mended 128 of 130 steps and filed these two. **The cause**: each runs beside other
  threads of its program, so the process's count is not the step's, and nobody read the thread's own.
- **Taken**: a lint's passes are each read on the thread that ran them (`phase.rs`'s `pass`) and added up; the report's reading says its own thread's seconds and
  those of the programs it started (`stretch_beside`).
- **Taken**: a lint line says the clock seconds of its passes too, `worked`, and `make step-times` tells its kind by those: side by side a crate's span is mostly
  other crates' passes, and by the span one that computes would be told as one that waits.
- **Rejected**: the span cut to the passes: `make ttt` and the lane place a lint by when it began and ended.
- **Rejected**: the process's own count: three passes at once would each be given the others'.
- **Measurements**: `measurements/2027-01-01/s3670-lint-and-cover-read/results.md`.
- **Reopens**: a line that says more seconds than the machine's cores have, or a lint told as waiting that computes.

## A crate's lint line says the bytes its passes wrote (2027-01-01, S3708, `time_judged_with_load`)

- **Weighed**: a further attempt after S3670, not enough because a plain bug: it moved the lint line to a writer of its own while S3684 put the bytes into the one it left. **The cause**: two tasks landed beside
  each other, and no test asked a lint line for its bytes.
- **Taken**: each pass's bytes are read where its processor seconds are (`phase.rs`'s `pass`), added up and said as `wrote`; the lint line's test asks for both.
- **Rejected**: the bytes read at the line's end, as the other steps do: side by side a thread ends the passes of several crates, and a crate would be given the others'.
- **Measurements**: `measurements/2027-01-01/s3708-lint-wrote/results.md`.
- **Reopens**: a lint line that says its processor seconds and no bytes.
