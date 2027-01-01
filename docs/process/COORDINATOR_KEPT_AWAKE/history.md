## A tree held off as stopped early: said as an orphan, or waiting (2026-12-28, S2751)

- **Measurements**: 2 of the 55 trees said as orphans from 2026-12-21 to 2026-12-29 (UTC) stood under a `run-early` hold that named what it
  waited for (`l7r-lane/watchdog.jsonl` joined to the lane log); 532 T25's wake of 2026-12-29T02:34:38Z started a desk helper for nothing.
- **Weighed**: a first attempt: `on_hold` read `make pool-hold` alone, while the status line also read the named run-early holds.
- **Weighed**: passing over every run-early hold, or those alone that name a time or a landing.
- **Rejected**: every one: a hold for the bound alone names nothing to wait for, and the status line shows its tree empty.
- **Taken**: `watchdog_idle_wake` as it stands; the watchdog and the status line ask one function whether a held tree waits.
- **Reopens**: a tree under a named hold said as an orphan, or one whose hold ended left with no builder and not said.

## The hold on a step said to wait on a landing is taken out (2026-12-29, S2945; the GM)

- **Weighed**: a further attempt after 489 T54, not enough because the rule was too loose: a task's landing named in a message is seldom a step of the
  session's. The words mended, or the hold taken out.
- **Taken**: out of `wait_for_conditions`, with `LANDING_OK`. `make owe` still refuses a landing said in words, naming its condition.
- **Rejected**: its words mended: the hold asks for the whole message a second time, and its pass is a line on the GM's screen.
- **Measurements**: `make guard-log GUARD=landing SINCE=2026-12-22T00:00:00Z`, 2026-12-29: 1 hold, on a line that put no step off, answered by the escape.
- **Reopens**: a landing the session slept past with its step in its last message alone.

## The lines `LANE_WAIT_OK` and `UNDERWAY_OK` give way to a command (2026-12-29, S2945; the GM)

- **Weighed**: a further attempt after "The line `UNFILED_OK`, and what a running filing is" (2026-12-24), 489 T55 and 477 T385, not enough because the rule was
  too loose: it moved one hold's line to `make stop-pass` and left the others' on the GM's screen. The two holds taken out, or their lines moved.
- **Taken**: moved: `make stop-pass RULE=underway` and `RULE=pool-idle`, for `under_way_said_held`, `lane_wait_running`, `owed_dispatch_stop` and `unwoken_stop`.
  A pass stands while what the hold named stands: the open batch, the owed dispatch, the stall by its clock's start, the owed items.
- **Rejected**: the holds taken out: they read what runs, not words alone. A reason checked at the Stop: the command refuses it at once.
- **Measurements**: `make guard-log GUARD=pool-idle SINCE=2026-12-22T00:00:00Z`, 2026-12-29: 4 such lines, one reason in 5 minutes.
- **Reopens**: a session asleep over work that a pass was given for, or a pass line in a message to the GM.

## What the session's reading buys (2026-12-29, S1634; the GM, RN-069)

- **Weighed**: a further attempt after 524 T13, S153, S1509, S1532, S1588, S1780 and S2928, not enough because other: they count what the session
  costs, and none sets it beside what was closed. The tasks closed a day by the log of hand-ins, or by the moves of the task files in git.
- **Taken**: the log: `make session-turns` prints the tokens the session read for each task closed that day. Answers RN-069 with `woken_only_to_act`.
- **Rejected**: git's moves: 319 and 347 on 2026-12-27 and 12-29, where 135 and 148 were handed in; the rest were withdrawn or left with the map project.
- **Measurements**: `make session-turns`, 2026-12-29: 0.16 to 2.64 million tokens a closed task over 13 days, the most on 2026-12-23.
- **Reopens**: a change that saves the session turns and leaves the tokens a closed task where they were.

## A wait on a filing woke in its place (2026-12-29, S2914)

- **Measurements**: from 2026-12-28T05:00Z to 12-29T18:40Z the ends of 89 background commands opened a turn; 34 were followed by nothing or by a
  look at the output alone (the transcript). 7 were waits on the log of a quiet job that files, 3 of them in the foreground command that had started it, and 7 a builder's brief printed, each answered by that builder's start.
- **Weighed**: a further attempt after S1532, S2442a and S2570, not enough because the rule was too loose: each named the filing, none the wait on it.
- **Taken**: `quiet_job` as it now reads. What the job does is read in its script, found in the transcript, since both are sent in one message.
- **Rejected**: every wait on a quiet job's log: 3 of the other 4 were a measurement the GM was then answered with. Records alone, sent in the
  background: over 2,957 commands the hook took 7, and 3 of them went on to look something up.
- **Rejected**: a foreground wait on a job that an earlier command started: of 44, none opened a turn, and each answered in its own.
- **Rejected**: the brief as a quiet job: its reader is the session, which starts the builder with it.
- **Measurements**: 2 of the 7 had gone on to brief builders. Such a step goes in the wait's own command, which then keeps its wake.
- **Reopens**: a step the session put off to such a wait's end and never took, or a wait on a filing that still opened a turn.

## A job that can wait goes on the owed list from the desk (2026-12-29, S2990)

- **Measurements**: from 2026-12-28T22:00Z to 12-30T05:00Z the helpers' reports held 21 `SESSION:` lines (`watchdog.jsonl`). By the builder's reading 5
  named work that could wait: 07:34, 09:19 and 15:07Z scratch to delete, 20:44 and 22:16Z a patch for `/diagram`, which the session only put on the owed list (#766, #770).
- **Weighed**: a further attempt after S1844 and S1925, not enough because the rule was too loose: `session-desk.md` told a helper to send up whatever it
  could not do, and nothing of what could wait.
- **Taken**: the helper writes the owed item itself, with a time or a condition. `desk_answers_first` stands as it reads: its owed items go to a helper when due.
- **Rejected**: a `WHEN=` in other words: `owed_due.rs` never finds it due, so the job would be lost.
- **Rejected**: a program that turns such a line into an owed item: whether work can wait is told by reading it.
- **Reopens**: an owed item of a helper's that should not have waited, or over one `SESSION:` line a day for work that could.

## Every change of the memory limit is recorded alone (2026-12-30, S2206)

- **Measurements**: 3 of the 5 needless wakes of 2026-12-27 (S1929) and 5 of 12 turns in the 3.5 hours looked at on 2026-12-28T01:47Z came of the memory
  limit's change: three from our line, two from the host's own notice. Nothing was decided or done in any.
- **Weighed**: a further attempt after 468 T129, 477 T546, S1509, 526 T20, S1793 and S1925, not enough because other: S1925 took the daily change by its hours and figures, and every other
  change still said 'Tell the GM this', though the GM or the host's timer had made it.
- **Taken**: every change's line is `info`, under `woken_only_to_act`. The GM asked that the session know what to do on such a message (489's
  request.md, "2026-12-18: the container's memory limit lowered from time to time"), not to be told of his own change; there is nothing to do.
  The host's own notice stays: no file of this repository sends it.
- **Rejected**: telling a change under 7 GiB alone: a compile the kernel ends there shows as a red.
- **Reopens**: the GM asks to be told of a change, or work lost to a lowered limit that a word to the session would have saved.

## A desk helper removes the scratch worktrees it made (2026-12-30, S2207)

- **Measurements**: on 2026-12-27 17:53Z a helper's two scratch trees of 425 MB each woke the session, a guard refusing to remove them
  (`docs/process/audits/session-desk.md`).
- **Taken**: `git worktree remove` of a tree in the helper's own folder, by its full path, passes.
- **Rejected**: the sweep takes them: they would stand for days, and the registration with them.
- **Rejected**: a relative name: git takes it for any worktree whose path ends in it.
- **Rejected**: `git worktree prune`: it acts on every worktree's record.
- **Reopens**: a helper's removal that reached outside its folder, or a helper's own tree sent to the session again.

## A helper's asks are fed to it, not put on its command line (2026-12-30, S3053)

- **Measurements**: on 2026-12-28T21:03:07Z a desk helper asked to end `l7r-gate measure trials look` searched for it with `pgrep -f`, matched
  its own command line, which held the ask, and killed itself (pid 3171866): no report, and the session woken with the ask at 21:03:15Z.
- **Measurements**: the cause: `agent_command` and `command` put the prompt on the `claude -p` command line.
- **Weighed**: a further attempt after S1844 and S1925, not enough because they settle what a helper is asked, not how it is handed over.
- **Taken**: every lane launch of those two feeds the prompt on standard input (`start_asked`), as builders' are.
- **Rejected**: the desk's two launches alone: the tier review, restart review, step readers, complaints, misses and pace readers had the same.
- **Rejected**: a helper told not to search by name, or to skip its own pid: a second helper's command line would still match.
- **Rejected**: the same for the model trials' runs: they (`trials/src/measure/model_trial/runs.rs`) keep the prompt as an argument, a trial running a recorded launch to be compared.
- **Reopens**: a lane agent found by a search for words of its prompt, or a helper that started and read no prompt.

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
