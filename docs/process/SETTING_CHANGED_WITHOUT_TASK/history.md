## A view on a setting told to the GM comes from its page (2026-12-29, S2892)

- **Weighed**: a further attempt after 529 T11 and S2518, not enough because nothing enforced the rule: the page and `make settled` were there, and the session told the
  GM twice in one talk what `compiler-places` should be, by load and an old trial, then filed S2890, a replay of its own. The choices: words in the main
  session's instructions, a Stop that refuses, or a read after the turn. The GM asked whether a hook was needed.
- **Taken**: `view_from_the_page`: a read after the turn, as S2916 has it, and `make task-add`'s refusal of such a title.
- **Rejected**: a Stop that refuses, as the task asked: S2916 took the Stop's word patterns out the same day, wrong in 27 of 44 firings, and a model's read is too long for a Stop.
- **Rejected**: the small model alone: about half of its wakes were wrong. The large one rules on what the small one lists.
- **Taken**: every final message is looked at, in a turn the GM did not start too. The plan review found that the first build passed over such turns, the case it was built for among them.
- **Rejected**: settings on the general page left out: with the large model ruling, 1 of 7 views on them is held.
- **Measurements**: `measurements/2026-12-29/s2892-setting-views/results.md`.
- **Reopens**: over half of ten wakes read found wrong, or the GM meeting such a view on a setting with a page that nothing flagged.

## A red is a promotion that failed, and no reds are compared across the day the count changed (2026-12-31, S3373, `judged_by_kind`)

- **Weighed**: a further attempt after S2626, which gave the sheets their reds, not enough because a case was left: 533 T04 ended the
  ejections that the figure counted. **The cause**: `pool.rs` read the lane's `eject` lines, the last of them of 2026-12-30T21:46:02Z, so a
  setting that breaks promotions would have shown nought on both sides. Nothing tied the figure to the step that wrote the lines.
- **Taken**: a red is one `integrate` repair whose `why` is `promotion`, by the names that the lane's own writer uses (`repair_type.rs`), so
  that a renamed one is renamed here too. It is charged to the last task handed in before its snapshot, since a red promotion does not say whose fault it was.
- **Taken**: hours before that moment keep the old count. The look, `make how-sure` and the known scatter never mix the two; `make
  tasks-landed` gives the reds of the later part and says so.
- **Rejected**: every task of a failed batch charged: a large batch would weigh more than a small one for one and the same repair.
- **Rejected**: the old hours counted again as failed promotions: they had no such repair, and their searches filed several for one red.
- **Reopens**: a promotion that fails and files no such repair, or a setting whose harm shows in the size of the repairs and not in their count.

## Whether validation ran is among what an answer held under (2027-01-01, S2510, `result_stands_while_near`; the GM)

- **Weighed**: a further attempt after S2518, not enough because a case was left: it keeps settings that are numbers, and validation is a switch, off since
  2026-12-22 by a hold of the lane with its setting at `on`. The GM: the number of places "we found to be optimal with validation switched off might be
  too low" (he meant too high) "while we're doing these kinds of checks". The choices: the switch as 1 or 0; or the lane's log.
- **Taken**: the log, which tells a hold too and goes back before this change, so the six answers kept for the two settings are compared without an edit.
- **Taken**: an answer told of already is told once more at a turn, since 11 of the 12 kept had been told of for something small.
- **Rejected**: the switch as 1 or 0: it stood at `on` all the while.
- **Reopens**: validation turned on and `make settled` silent on `builders`, or an answer called OWED AGAIN for a hold of an hour.

## A look tells how long one fixed compile takes, reckoned from the samples and not timed (2027-01-01, S3493, `trial_looked_at`)

- **Weighed**: a further attempt after 529 T11, not enough because a case was left: its look judges by tasks an hour, which move so much by themselves
  that one trial seldom tells. **The cause**: tasks differ in size, where a fixed piece of work does not.
- **Taken**: `make fixed-compile`, and its line at the looks of `builders` and `compiler-places`: the time from the samples of processor wait and speed,
  and the builders over it. Against S2505's 352 timed compiles it went at 0.99 by the hour.
- **Taken**: it explains and does not judge: of two hours it named the one with more tasks 70 times in 100.
- **Rejected**: a compile timed every few minutes, as the task's title has it: it tells no more, loads a full machine, and has nothing for the hours before
  a set unless it runs always.
- **Rejected**: the builders over the time as a figure that judges: 50 stretches of two hours a side to show a fifth, and the power limit moves it.
- **Measurements**: `measurements/2027-01-01/s3493-fixed-compile/results.md`.
- **Reopens**: a fixed compile timed by hand over an hour that is a third or more off what `make fixed-compile` says of it.

## What the reviewer notes still asked of the counts (2027-01-01, S3622, `judged_by_kind`, `trial_looked_at`)

- **Weighed**: a further attempt after 529 T11 and S3370, not enough because left by plan: each met the main ask of RN-197, RN-241 and RN-252, and S3429 ruled on the rest.
  **The cause**: the marks named a rule and not the sheet where the figures stand.
- **Taken**: what was asked of each step up is on `.settings/sheets/builders.md`: memory and kills, the processor's stall beside the cores in use, the wait for a
  place, and builds with no further place to take. Its `make tier-counts`
  prints the conflicts met at the hand-in. They explain a trial and do not judge it.
- **Taken**: of 37 times a limit was lowered since 2026-11-28, 34 stood as high again later. The other three each followed the GM's word or question. None of the 11 since 2026-12-24, when a bug under load was first ruled to keep the
  load on, gives a kill or a crash as its reason.
- **Rejected**: "never a reason to hold builders", of the week's usage (RN-197): the GM's later words put the token spend first (2026-12-28), and the counts were lowered for it. What
  stands is that the soft cap is theirs.
- **Rejected**: the turns an hour of builders and sessions beside each trial (RN-241): turns are what work costs, and the price of a finished task is on every sheet.
- **Rejected**: the processor's use parted between compiles, tests and hooks at each trial (RN-252): `make step-times` lists the steps by what they take, each day.
- **Measurements**: `measurements/2027-01-01/s3622-limits-lowered/results.md`.
- **Reopens**: a trial whose answer turned on something the sheet does not name.

## An open trial that nobody's decision opened is closed by hand, with its reason (2027-01-01, S3725, `trial_looked_at`)

- **Weighed**: a first attempt at this trouble: 529 T11 ends a trial unjudged only where its setting is set again, which opens another. On 2027-01-01 an unfinished hook test set
  `builders` to 4 in the real tree, and the restore six minutes later opened a trial of 4 to 8 that nobody had asked. **The cause**: a set is the only event that closes a trial
  early, and every set is taken for a decision.
- **Taken**: `make trials SET= VOID=<utc of its set> WHY=`: the trial is named by the time of its set, so that none opened meanwhile is closed in its place, and it stands in the list with its reason.
- **Taken**: a look asks again, before it writes, whether its trial is still open, since it takes minutes.
- **Rejected**: a word on the set that opens no trial: a stray test does not say that it is one, and a restore known by its words would be a guess.
- **Rejected**: the trial taken out of the log: the value did move, and the looks of other settings have to see it.
- **Measurements**: `measurements/2027-01-01/standalone-s3725-nobodys-move/results.md`.
- **Reopens**: a trial closed so whose set was somebody's decision, or whose figures were unwelcome.

## Before a count is judged, which builds held a task up is read, by their length (2027-01-01, S2659, `held_minutes_read_first`)

- **Weighed**: a first attempt at this trouble: 529 T10 put the waits and the compile minutes on the two sheets, each as one sum. The GM, 2026-12-28: fast and slow builds may be "a categorically
  different type of problem", and speeding up what runs beside a slower thing "probably does not help us very much". **The cause**: no table parted builds by length, or the minutes that hold a task up from the rest.
- **Taken**: `make build-lengths`, on the sheets of `builders` and `compiler-places`, so the look keeps it; four lengths, each past the build's own wait, since a log line holds both and a fast
  build that waited would count as a slow one.
- **Taken**: a build holds its task up while its session waits for it in a call, and nothing of its make beside it ends later. Such a call names its make, or was open when the build began, or names no make and
  lasts 10 s: the plan review found that builders wait in scripts, which name none. The queue's length is from the waits already logged, as the GM asked.
- **Taken**: each of the two sheets names the other's count, `short-places`, `critical-places` and `build-wide` as settings that spoil its trial, and as rival next trials of one move each.
- **Rejected**: `make task-time`'s booking read for it: it books whole runs to categories and keeps no build's length.
- **Rejected**: a value refused where the table was not read: a reading cannot be told from a run.
- **Measurements**: `measurements/2027-01-01/s2659-build-lengths/results.md`.
- **Reopens**: a count moved on a class whose minutes held no task up, or a class whose edge parts builds that behave alike.
