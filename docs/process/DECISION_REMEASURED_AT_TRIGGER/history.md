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

## The script of S2882's look gives its number within the time a look has (2027-01-01, S3721, `process_change_looked_at`)

- **Weighed**: a further attempt after S3247, not enough because a case was left: it named S2882's script as one that takes minutes and left it. **The cause**: a
  counting script was never timed on the span its later looks read; this one asked karo-guard for all 69 suites at every promotion.
- **Taken**: it asks only about suites found red, six at once, and halves the promotions before each to find the one it had passed in.
- **Rejected**: one query for each distinct change, as the task proposed: every change was a different one (105 of 105).
- **Rejected**: a longer limit for a look's command: it would hold the round of looks for a script that need not take so long.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-31/s2882-older-tools/results.md`.
- **Reopens**: a look's command stopped at its 600 s.
