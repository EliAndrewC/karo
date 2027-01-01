## What asks if named work has moved (2027-01-01, S3657, `watchdog_idle_wake`)

- **Weighed**: a first attempt at a part of RN-239: the progress check of 2026-12-22 asked if things ran, and never if the named work had moved. **The cause**: that check was the session's own.
- **Taken**: no change: the finding `priority-unmoved` asks it each minute, at an hour unmoved. Answers RN-239 with `watchdog_idle_wake`.
- **Reopens**: work the GM named found unmoved for over an hour by the GM first.

## Nothing the session sets waits on main (2026-12-30, S3071)

- **Measurements**: read 2026-12-30 from `.git/karo-owed.jsonl`: since 2026-12-21, the date of the last commit on main, 26 items were owed on `landed:`, 10 on
  `on-develop:`; ten `landed:` items stood open, the oldest from 2026-12-20. The same night `on-develop:` read HOLDS NOW for S3061, S2457
  and 532 T52, all open: it asked whether `develop` had the task's line, which it has from the filing on.
- **Weighed**: the GM's words of 2026-12-30: "Can you add a tooling fix that stops you from waiting on main?", and "a special override for when we actually do
  want to wait on main so long as it's a special override with like a special explanation needed".
- **Weighed**: a further attempt after S1817, 489 T54 and 468 T94, not enough because `on-develop:` asked for the line alone and a landing on main was taken for the end.
- **Weighed**: every wait that could be set on main: `WHEN=` and `COND=` (`landed:`, `batch:`, a `ref:` of main), a `WHEN=` in words that names main,
  `ON=lane:` of `pool-hold` and `run-stop`, a sleeping loop. Read as `develop`'s or the shared tools' already: `waits-on`, `ON=F<n>`,
  `ON=tools:`, and `until <task> lands` in a builder's report.
- **Taken**: each is refused with the form to type, then `MAIN_OK=`; its reason is kept in the item, or in the hold's reason.
- **Taken**: `on-develop:` holds once each task is finished there, its line ticked or its file closed.
- **Taken**: open `landed:` items are turned by the first reading or `make owed`, the old condition kept in the row's `turned`.
- **Rejected**: taking the forms out: a push itself is sometimes what is awaited.
- **Rejected**: turning a `batch:` item: it names no task. None stood open.
- **Reopens**: an item found waiting on main with no reason kept, or a reason under `MAIN_OK` that `develop` would have answered.

## A failed filing is told the session, and one of the two mends it (2026-12-30, S3099; the GM)

- **Weighed**: the GM's words of 2026-12-30: "Is the filing being refused without you noticing something that can still happen? Do we have a fix for it?"
- **Measurements**: `karo-lane/lane.jsonl`, 2026-12-25 to 2026-12-30: 144 of 485 quiet jobs asked something at their end, 20 of them over a refused filing,
  designation or withdrawal; none was told the session once the watchdog had read it. On 2026-12-30 one refused at 06:52Z was folded into S2719, off
  every list, and the GM had been told it was filed; at 16:10Z the session and a helper both refiled, and S3086, S3087 and S3089 were second copies.
- **Weighed**: a further attempt after S1532 and S1844, not enough because each looked at the wake alone: the one hid the good end, the other gave the
  failure to a helper, and neither said it to the session.
- **Weighed**: refused filings alone, or every quiet job that failed.
- **Taken**: every one, by `failed_job_told`: a note a rename gives to the session or to a helper, and the helper's result back as a line.
- **Rejected**: refused filings alone: a failed landing or hand-in is redone by both in the same way (2026-12-30T16:19Z, a job the session had rerun already).
- **Rejected**: a helper told to look first whether the session is at it: S3084 was filed by the session while the helper worked.
- **Rejected**: told before a call: a refusal of the call would drop the line.
- **Reopens**: a filing said to be made that was refused, or one failure mended by both.

## The hold over unfiled work is said once (2026-12-30, S3125; the GM)

- **Weighed**: a first attempt at this trouble: S2047 and the others at this rule made the hold see more. On 2026-12-30 the same hold was said 22 times
  in 4 minutes to a session at the usage cap, which refused it both the filing and `make stop-pass`.
- **Taken**: `wait_for_conditions` has it said once a session for the same work, and again once that work changes or the GM writes. The cause does not matter.
- **Rejected**: the usage cap read by the hook: the next cause would repeat it the same way. The holds on owed and under-way work, changed likewise:
  each reads the words of a message, not a standing state, and neither was seen to repeat so.
- **Reopens**: work left unfiled for an hour after a hold said once, that the session could have filed.

## An alarm set as a quiet job is refused (2026-12-30, S3139; the GM)

- **Measurements**: on 2026-12-30 the session set an alarm as a quiet job that ends `exit 3`, to tell the GM that promotion ran a new process. It ended
  at 21:49:53Z, a helper took it for a failure, and the GM heard at 22:06Z, by asking. Of 464 quiet jobs since 2026-12-25 31 were made to fail on
  purpose or named an alarm; the rule takes those and no other (the session's transcripts, each call read with its script).
- **Weighed**: a first attempt at this trouble: S1532, S2442a, S2570 and S2914 were against wakes too many, and S3099 settled who mends a failure.
- **Weighed**: `make quiet-job WAKE=1`, whose end the watchdog would bring to the session past its desk, or a refusal that names the way there is.
- **Measurements**: a background command sent with no `timeout` lives as long as it needs, one 625 minutes, and its end wakes the session whatever its exit.
- **Taken**: the refusal, in `quiet_job`, before the job starts; a script the hook made is let by, since its filing would be lost.
- **Rejected**: `WAKE=1`: a second way to do what `WAKE_OK=` in the background does.
- **Rejected**: every script that holds an `exit 3`: most say so of a filing that failed.
- **Reopens**: an alarm that ended as a quiet job, or a sound job refused as one.

## What a quiet job filed is told the session at its next call (2026-12-30, S3026, `quiet_job`)

- **Weighed**: a further attempt after S1532, S2442a, S2570 and S2914, not enough because the rule was too loose: each took a wake away and left the
  result in the job's output, for the session to fetch. S3099 told it the failures alone. **The cause**: the only word of a good end was a
  line in the lane's log, "nothing owed", with neither the number nor what was held back.
- **Measurements**: the second look at S2442a counted three outputs opened. `SnWZZNTE` was read for its task's number, and `AhrqpeiC` held a feature
  back that its end did not say. The third, `mogZjFQh`, had failed, and S3099 has told such ones since.
- **Taken**: the note S3099 made for a failure, for a good end too: the tasks filed and what the last `file-staged` held back, or the output's last line
  where it names neither. It is told at the next call or prompt, opens no turn, and goes to no helper.
- **Taken**: every quiet job, not those named `filing-` alone: the session sends its own scripts to file as well. A wait the hook ran
  apart is left out, since the job it waited for is told.
- **Rejected**: the wake given back to a filing whose number is wanted: S2570 counted 18 of 19 such turns that only asked how it had gone.
- **Rejected**: the number noted by the job's stand-in for `make`: it sees the exit code and not the output, and would have to stand in its way.
- **Reopens**: a good end's output that the session still opened to go on, or a result told that was not so.

## The Stop held over an owed review goes with the review (2026-12-31, F534.T02, `owed_dispatch_stop`)

- **Weighed**: the hold kept, or taken out. **The cause**: it read the lane's lines for a batch's review or a fix-up's check that was owed and not
  dispatched, and nothing writes such a line once that review is taken out.
- **Taken**: out. An open batch still holds a Stop by `lane_wait_running`, and an owed item by `unwoken_stop`.
- **Rejected**: the hold turned to an owed fix-up builder: the lane's runner starts that one, and the lane wakes the session where it fails.
- **Reopens**: work of the lane's left owed to the session over an ended turn, nothing set to wake it.

## News for the GM wakes the session once (2026-12-31, S3339, `asks_nothing_kept`)

- **Weighed**: a further attempt after S2441, not enough because of a plain bug: the rule says once, and the code looked only four hours back for the wake it had made, so
  item #862 woke the session again. **The cause**: the wake was sought in a stretch of time, not since the news came.
- **Taken**: the watchdog's log is read back to when the oldest due news came, and news that a turn's end was held over wakes nobody after.
- **Reopens**: news of which the GM first heard a day late because no second wake said it.

## Promotion's repair is found by being open, not by staging's tip (2026-12-31, S3432, `promotion_idle`)

- **Weighed**: a further attempt after 533 T14, not enough because a case was left: T14 left the idle watch finding the repair by a red batch of `staging`'s very
  tip, and 30 of the 30 lines since 533 T04 were said over a repair in work. **The cause**: the runner and the watchdog each had a reading of their own of what
  holds promotion, and 533 changed the runner's alone.
- **Taken**: one reading, `repairs::promotion`, asked by both. A repair nobody works is still told as a freeze.
- **Rejected**: the last red batch looked up in the lane's log whatever the tip: a second reading still, which the next change of the runner's would leave behind.
- **Measurements**: `measurements/2026-12-31/s3432-idle-over-repair/results.md`.
- **Reopens**: a line that calls promotion idle over a repair in work, or a repair nobody works that no line names.

## A desk helper past its time hands on what it left (2027-01-01, S3522, `desk_answers_first`)

- **Weighed**: a first attempt at this trouble: S1844 set the bound and gave the whole ask back, and nobody complained of it till turns an hour stood at 4.5.
  **The cause**: what a helper had finished was known to it alone until its one report, so that its end at the bound left nothing to hand on.
- **Measurements**: `measurements/2027-01-01/s3522-handed-on/results.md`: 4 of the 53 helpers of 2027-01-01 passed the bound, against 1 of 742 in the six days before. They
  had finished points, and 23 to 29 of their minutes went on commands that took over 45 s each.
- **Taken**: notes of each finished point, and a next helper with the asks and those notes, three in all. One that died with no report is handed on alike.
- **Taken**: news among the notes is told at the bound, and no finding is laid a second time while helpers still have it.
- **Rejected**: a longer bound: a helper that hangs would be found later, and the points done would still be lost at its end.
- **Rejected**: the points cut out of the ask by the program: an ask is free text, and a point cut wrongly is lost. The next helper has all of it, and what is done.
- **Reopens**: an ask that wakes the session after three helpers, or one handed on that ended nowhere.

## A desk helper's work and a stopped filing are told once, not held again (2027-01-01, S3521, `wait_for_conditions`)

- **Weighed**: a further attempt after S3125, not enough because a case was left: it says the same lines once, and a helper's lines change as it works.
  By `make guard-log GUARD=unfiled`, 8 holds since S3125: 4 over what helpers then at work had made, 2 over commits whose filing had stopped, 2 over work
  truly left. **The cause**: a helper of the desk is a process in no list the hold read, and a stopped filing left no trace in the tree.
- **Taken**: `wait_for_conditions` as it now reads: what was made since a helper at work began waits for its end, told at the next call, once for the same work; a stopped
  filing leaves its words in the tree's git directory, and each hold gives them, the commits it tried named once an hour.
- **Rejected**: nothing said of a helper's work: a commit of the session's own, made meanwhile, would go unseen for up to 30 minutes.
- **Rejected**: a helper's hand `git commit` refused without its filing: the two among these cases were a `spec-cycle`'s and a `spec-amend`'s, which file at their end.
- **Rejected**: a hold at each new commit whose filing stopped too: S3494 mends the stop, and another hold tells nothing new.
- **Reopens**: work of the session's own, or of a helper that ended, off `staging` for two hours with no hold over it.

## A low power cap is told the GM once a stretch, and not at night (2027-01-01, S3486, `low_cap_told`)

- **Weighed**: a first attempt at this trouble. On 2026-12-31 the cap stood at 17 W from 8:00 to 11:20 PM, the ice pack being warm, and was found by hand from a session's own log. **The cause**: the GM
  alone can change the pack, and nothing told them it was warm; the temperature, 81 C in both cases, hides it.
- **Taken**: a finding of the watchdog that wakes the session at once and not by the desk, since only the session writes to the GM. 4 in 5 samples, for the cap is raised for some minutes at a time in such a stretch.
- **Taken**: nothing from 12 to 8 AM, when a low cap is expected; one line after it.
- **Taken**: the note by which an overload is said once is now `noted.rs`, which both use.
- **Rejected**: the finding held to the temperature, or to the fan: the first does not tell the two apart, the second is said beside the cap.
- **Reopens**: a notice of which the GM says that the pack was cold, or an evening's low cap of which they first heard from someone else.

## A retired agent no longer passes the hold on a filing (2027-01-01, S2629, `wait_for_conditions`)

- **Weighed**: the Stop's hold over unfiled work passed a decision's directory where a `verdict-apply` ran, an agent retired with the last
  conversion (`CLOSE_OUT_RUN_BY_SCRIPT`).
- **Taken**: `spec-cycle` and `spec-amend` alone pass what they write; a decision's directory is no running agent's own.
- **Rejected**: leaving the name in place: a pass nothing uses is read as a rule in force.
- **Reopens**: another agent that commits in the coordinator's tree.

## A task counts as closed once, and by the line of its work done (2027-01-01, S3485, `woken_only_to_act`)

- **Weighed**: a further attempt after S1634, not enough because a plain bug: it took the usage log for the log of work done. **The cause**: that log
  holds a task withdrawn as found built already in the same form as one done, and a bundle's line names a task of another feature by its number.
- **Taken**: the `done` lines of the pool's log, each task under its own feature, on the day of its first such line.
- **Rejected**: the usage log less the pool's withdrawn tasks: two logs read for what one says, and 24 tasks that were withdrawn had a `done` line too.
- **Rejected**: a mark of the withdrawn in the usage log: its lines up to today would stay without one. The reports that read it are S3532.
- **Measurements**: `measurements/2027-01-01/s3485-closed-once/results.md`: 13 of 13 days counted too many, 2026-12-20 by 180 of 336.
- **Reopens**: a day whose count is not that of the distinct tasks with a `done` line.

## The wake and the prompt line read the session's own shells as work at hand, as the Stop does (2027-01-01, S3601, `reminder_taken_on`)

- **Weighed**: a further attempt after S1832 and S3596, not enough because a case was left: `owed::remind` alone was given the shells, so
  `due_idle`, `held_open`, `Reads::made` and the watchdog guard's `ended` said an item its own script was closing. Read in the code, not
  seen happen. **The cause**: each caller of `AtWork` puts together what counts as work at hand.
- **Taken**: one reading, `karo_lane::session_shells`; `due_idle` and `held_open` take a `Running` that each caller must fill with the
  shells too. A shell that has run past `quiet_job::KEEPS` holds nothing, as all work on an item.
- **Rejected**: a bound on the wake alone: the Stop's reading would differ from the wake's again, as `owed_due.rs` shows they did.
- **Reopens**: a wake, Stop or prompt line over an item that a background shell of the session's was closing.

## No alarm for every kind of run, and no count of alarms answered by waiting (2027-01-01, S3623, `progress_judged`)

- **Weighed**: a further attempt after 501 T34 and S1639, not enough because a case was left: RN-238's reviewer asked whether every kind of run with a usual time has an alarm, within minutes, and how often
  one was answered by waiting. Neither was answered. **The cause**: both entries weighed the promotion that the GM had asked about.
- **Taken**: the alarm as it stands. The GM asked that a run of a couple of minutes that goes on "for over an hour and a half" fires one. Of 1,473 promotion checks from 2026-12-25 to
  12-31 none passed an hour. Answers RN-238 with `slow_run_answered`.
- **Rejected**: the 30 minutes lowered to 15: 61 runs passed 15 minutes and 7 passed 30, so up to eight times the alarms, each an answer owed, for runs that ended within 40 minutes.
- **Rejected**: an alarm for each other kind of run: `still_command_said` tells of any command that does nothing, `compiled_twice_said` and `lane_stall_said` of a builder's check
  and a hand-in. The daily review names each step whose slowest runs stand out (`PROCESS_REVIEWED_DAILY.wide_gap_flagged`). Runs past 30 minutes and three times their usual
  time fell to few after 2026-12-26, and `make builder-checks` had none after 2026-12-28.
- **Rejected**: a count of alarms answered by waiting: `slow_run_answered` takes no such answer, but asks for a cause and says the flag again until one is given.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3623-five-notes/results.md`.
- **Reopens**: a run of any kind past an hour and three times its usual time that the GM finds first; or `builder-checks` among those of `long-runs.py` on three days of a week (a GUESS).

## A desk helper has the runner do an amendment, and does what an ask only says to send up (2027-01-01, S3686, `desk_answers_first`)

- **Weighed**: a further attempt after S1844 and S2990, not enough because the rule was too loose: the helper's page sent every spec or plan cycle up, since it
  could not wait for one, and was not mended when S2616 made the cycle a program that nobody waits for. **The cause**: what a helper may not do was written down as it stood on one day.
- **Measurements**: `measurements/2027-01-01/s3686-cycles-sent-up/results.md`: 3 amendments sent up on 2027-01-01, and a trial's start and news for the GM because the ask said to wake the session.
- **Taken**: the helper asks by `make spec-cycle`; the end goes to the helper free then, and a stopped cycle's line holds what was asked, so that it can be asked again.
- **Taken**: an ask's own words "wake the session" decide nothing where its condition holds and it says what is to be done.
- **Taken**: the refusal of the session's own spec write names `make spec-cycle` alone, since the agent's end opens a turn.
- **Rejected**: a program that turns such a `SESSION:` line into an ask: the request's section and what is to change are told by reading.
- **Rejected**: the good end of a cycle logged alone: what waits on it would be found by nobody.
- **Reopens**: an amendment of a helper's that the GM's words did not bear, a hold of theirs lifted with no go on record, or a stopped cycle that nobody took up.
