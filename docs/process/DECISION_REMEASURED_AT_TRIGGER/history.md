## A trigger whose sample is full goes with the change that mends its miss (2026-12-30, S3209, `process_change_looked_at`)

- **Weighed**: a further attempt after S2976, not enough because the rule was too loose: it leaves the cases before a mend out of a later look, and
  said nothing of a sample that can get no case after it. S2609's figures read the pairs of `second_plan_reads`, which stop at ten. All ten were
  read at look 2, which filed S2992, and S2645 mended the page. Look 3 could count them again, or find nothing to count and be filed as unread.
  **The cause**: nothing asked the change that mends a miss what is left for the old trigger to read.
- **Taken**: S2609's trigger is taken out of `CHECK_AGENT_PINS_ITS_TIER`. S2645's asks its three questions of every section judged since the mend:
  faults let by, blocks, verdicts given. The card and question 4 of `tooling-checklist.md` ask the same of the next such mend.
  Answers RN-020 with `process_change_looked_at`. Answers RN-042 with `process_change_looked_at`. Answers RN-044 with `process_change_looked_at`.
- **Rejected**: the trigger kept for its third look: no pair can be added, so it can say nothing of the mended page.
- **Rejected**: a check that refuses such a trigger: that a sample is full stands in the code that draws it. Of the 869 triggers standing on
  2026-12-30, searched for figures over pairs, a first so many or a fixed time, no other had its miss mended by a later change.
- **Taken**: of the notes judged again (S3625): Answers RN-239 with `process_change_looked_at`.
- **Reopens**: a miss filed by a look on cases that an earlier look had read and a landed change had mended.

## Every reader of the load takes it only over the hours in which steps ran (2026-12-30, S3210, `time_judged_with_load`)

- **Weighed**: a further attempt after S3010, not enough because it mended `make pace` alone. **The cause**: each caller handed
  `machine_load::over` a whole window, idle hours included.
- **Taken**: `over` narrows its spans itself to the steps of the event logs (`machine_load/ran.rs`), so no caller has to; where no log
  tells of a step the whole spans are read. Over one day the processor stall was 4.9% in all hours and 15.1% in the 5.5 h steps ran.
- **Rejected**: each caller picking its own spans, as S3010 did in `pace/busy.rs`: five callers and the watchdog, and the next one forgets.
- **Rejected**: a stall floor on the samples: a floor is a guess (S3010).
- **Reopens**: a load again moved by hours in which nothing it judges ran.

## The follow-ups filed before a miss was checked are sorted once (2026-12-31, S3241, `process_change_looked_at`)

- **Weighed**: a further attempt after S3199, not enough because other: it has a miss checked before it is filed, and 167 follow-ups filed before
  that stood open with nobody having asked. **The cause**: a miss was filed as it was read; S3199 took that away for new ones.
- **Taken**: each was put through S3199's four questions by one reader, from its text, its later looks, the commits since and the commands run
  again. 71 are closed, 32 joined to a task that stays, 64 kept with the loss and the severity noted in each: 1 critical, 4 major, 58 minor, 1 theoretical.
- **Rejected**: a small true fault closed as not worth its tokens: that is the GM's to say.
- **Rejected**: an agent for each, or four over all: most were settled by a command or a commit that served many at once.
- **Measurements**: `measurements/2026-12-31/s3241-follow-ups/results.md`.
- **Reopens**: a task closed here filed again by a look for the same figure, or a kept one that its builder finds to be no fault, more than one in ten (GUESS).

## A true miss becomes a task only where it is worth one (2026-12-31, S3341, `process_change_looked_at`)

- **Weighed**: a further attempt after S3199, not enough because a question was missing: its four ask whether a miss is true, and none whether it
  is worth its mend. S3241 then kept 64 true ones, and 27 of them were held as not worth building. **The cause**: whatever was found true was
  filed, and what it costs was asked only afterwards, by hand.
- **Taken**: the same agent answers four things more in the same reply, and a miss let go is `small`, kept in the record and asked anew at the
  next look; a figure in words has a third look for that. The tool puts a line found too strict right in the trigger. An answer left out files the
  task. The three times, 2.20 dollars and 8 minutes are GUESSES.
- **Rejected**: a second agent for the four: the first has the cases open already.
- **Rejected**: the closing of the held follow-ups on this replay: its reader had seen how they were sorted. A blind one is owed first.
- **Measurements**: `measurements/2026-12-31/s3341-worth-replay/results.md`: 26 of 27 held ones let go, 23 of 32 listed ones kept, not blind.
- **Reopens**: a blind replay that lets go more than 9 of the 32, or a `small` miss that a later look finds to have been worth a task.

## The four worth-a-task questions stay as they are after a blind reading (2026-12-31, S3342, `process_change_looked_at`)

- **Weighed**: a further attempt after S3341, not enough because other: its replay was not blind. Its **Reopens** came true: a blind reading let
  go 21 of the 32 listed ones, above 9. The 32 were listed in one quick pass, so each of the 21 was looked at again as it stands: 17 are
  mended, not seen of late, or cost less than their mend, and 4 (S2661, S2572, S2608, S2500) cost more.
- **Taken**: no change to the questions, 4 of 65 being under 1 in 10. By the answers 48 follow-ups are closed and 6 freed for building.
- **Rejected**: the questions reworded so that the 21 are kept: it would fit them to a list that was no answer key.
- **Rejected**: a cost nobody measured answered as "not known". Three of the four misses are of that kind, too few to change a question for.
- **Measurements**: `measurements/2026-12-31/s3342-blind-replay/results.md`.
- **Reopens**: a `small` miss that a later look finds to have been worth a task, above 2 (`LATER` of `s3341-worth-replay/closed.py`).

## The look at standing things is the end of the notes it was made from (2026-12-31, S3370, `standing_things_looked_at`)

- **Weighed**: a further attempt after S2166, not enough because a case was left: its eight notes still stood as unfinished. **The cause**: the look was made and the notes' marks were not set.
- **Taken**: no rule changes. Answers RN-025 with `standing_things_looked_at`. Answers RN-027 with `standing_things_looked_at`. Answers RN-054 with `standing_things_looked_at`.
  Answers RN-136 with `standing_things_looked_at`. Answers RN-160 with `standing_things_looked_at`. Answers RN-222 with `standing_things_looked_at`. Answers RN-241 with `standing_things_looked_at`.
  Answers RN-242 with `standing_things_looked_at`. S3427 adds the hooks, reviews and duties.
  Answers RN-001 with `standing_things_looked_at`. Answers RN-002 with `standing_things_looked_at`.
- **Reopens**: the look due 2027-01-27 is not made.

## The look at what stands takes in the hooks, the reviews and the duties (2026-12-31, S3427, `standing_things_looked_at`)

- **Weighed**: a further attempt after S2166, not enough because a case was left: its lists held no hook, review or duty asked what comes of it for what it costs.
  **The cause**: our question lists are asked of new work alone.
- **Taken**: a ninth kind, in `standing_things_looked_at`. The first time, the whole list of hooks and reviews was read and the three
  worst hooks were filed: the README guard to become one check at the commit and the hand-in (S3446), the refusal of the session's ninth command in a row
  (`COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over`) to come out (S3444), and the look after a script to be left out in builders' trees (S3447). Each needs Rust, and
  this was built in a tree that compiles none. No note of the process reviewer's is answered by it: those the task names are in S3445.
- **Rejected**: a look of its own for hooks and reviews: the same reader goes over the same settings on the same day.
- **Rejected**: setting `coordinator-by-hand` to 0 now: the GM asked for that rule to be held by a tool, so its end is weighed and told them, not switched.
- **Measurements**: `measurements/2026-12-31/s3427-standing/results.md`.
- **Reopens**: none of the three worst landed by the look due 2027-01-27; or a hook found by hand to cost more than it gives that `hooks.py` had shown.

## Times under two power caps are not compared (2027-01-01, S3486, `time_judged_with_load`)

- **Weighed**: a further attempt after S3210, not enough because a case was left: S2306 had the speed said, and nobody read the power cap, so `compiler-places` went from 13 to 10 on a window at 17.5 W
  held against one at 20.8. **The cause**: a time depends on how fast the processor may run as well as on what waits for it, and only the second was counted.
- **Taken**: the mean cap of a span stands in `machine_load`'s load, so each tool that says the load says it, and those that give a word refuse one where the caps are 1.1 times apart. Under like load the speed was
  0.65 GHz at 17.5 W and 1.38 at 25.
- **Taken**: a look goes by direction, since it holds a figure to a line and not to the other window.
- **Rejected**: the commonest cap of a span: both windows of the case above had some 18 W most often.
- **Rejected**: a line of 1.05: 15 of 21 neighboring spans of four hours would not have been compared, with 1.1 it is 6.
- **Rejected**: a time put right by the speed: S2330 asks whether it may be.
- **Measurements**: `measurements/2027-01-01/s3486-power-caps/results.md`.
- **Reopens**: a value set or a task filed on times of two caps; or trials not judged for their caps three times in a row, which a longer span or hours picked at one cap would mend.

## A time is judged by the processor's speed beside the wait (2027-01-01, S3520, `time_judged_with_load`)

- **Weighed**: a further attempt after S2306, not enough because a case was left: it had 23 minutes of samples that held the speed and left the
  question to S2330, with its test set beforehand. S3486 keeps times under two caps apart, and the speed moves within one cap too, as more cores work.
  **The cause**: a time depends on how fast the processor runs as well as on what waits for it, and the factor held only the second.
- **Taken**: the factor is (1 + wait / 12) over the speed to the power 0.5, in `machine_load`, so every tool that judges by it has it. S2330's test is met on four
  days: a scatter of 0.79 to 0.86 times the wait's alone, and hours 1.83 times off at the 90th percentile for 2.10. Where most samples of a span hold no speed, the wait alone.
- **Taken**: `make step-times` takes it out of a run's time, told at 1.28 GHz, the middle speed, so that the days on record before stay comparable; what a low cap
  may still explain of a flag goes from 2.1 times to 1.45.
- **Rejected**: the power 1, which told one compile best: it excuses 21 of 107 real doublings for 15, and is no nearer hour by hour.
- **Rejected**: S3486's line between two caps dropped now that the speed counts: half of a speed's effect or more may stay in a time.
- **Measurements**: `measurements/2027-01-01/s3520-speed-in-the-factor/results.md`.
- **Reopens**: the looks' script finding hours further off with the speed than without, or a quarter of real doublings excused.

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
