## Work the GM named holds no other start back by itself (2027-01-01, S3657, `first_at_every_wait`)

- **Weighed**: a first attempt at the question RN-239 asks: does a tool hold other starts back while named work is unworked or unlanded? **The cause** of the night it tells of: none of the
  named work was on the list, and its builder waited for a promotion and for compiler places.
- **Taken**: no start is held by itself. Named work has the next free tree, its filing's wait passed over, and the next compiler place; once one builder has it, a second tree left idle brings it no nearer.
- **Taken**: where the GM wants nothing else begun, `make designate` does it: `POOL_TREES_KEPT_BUSY.designated_only` picks that work alone, and what it waits on, until all of it is done.
- **Rejected**: every other start held until each named task lands: 8 names may stand at once, each one builder's, so most of the trees would stand idle for hours.
- **Reopens**: a task among the first 8 names that waits over an hour (GUESS) for a tree, a place or its landing while work below it goes ahead.

## A number orders the queue, savings of time and tokens in proportion (2026-12-31, S2451, `perf_by_benefit`, `rank_order`, `policy_record`)

- **Weighed**: a further attempt after S2456, not enough because it judged by builders' minutes alone; the GM, 2026-12-28: "We are trying to save both
  time and tokens", and "the whole point of having priority be a number is that it can represent a multiple". Its five classes against a number of
  the same classes plus the saving's size, over its window and the 2.5 days after
  (`measurements/2026-12-30/s2451-number/results.md`).
- **Taken**: the number. It loses 80 and 45 minutes to waiting for 100 tasks finished, where the five classes lose 96 and 27 and the order before 135
  and 40; tokens 0.70 points of a week where they lose 2.45 and 1.73; critical bugs wait as long as under the classes.
  Measurements stand next after critical bugs, ahead of savings, as the GM ruled on 2026-12-16 ("the next priority down, even in advance of other bug
  fixes or tooling tasks or process improvements"); that is why it loses more minutes than the classes in the second window, most of it by one task.
  A very large saving still passes a measurement of no said size: one above 500 min/day or 2.5% of a week.
- **Rejected**: age (each weight tried lost more minutes or as many), so tasks that are neither bug nor saving wait as they did, 702 not started where 677 were; measurements
  behind savings (76 and 18 minutes) or behind bugs too, against that ruling, which is the GM's to change; the size with no class points (critical bugs wait 431 at the middle).
- **Reopens**: critical bugs waiting over 10 tasks at the middle, or tasks that save and were filed since waiting over 50 in more than 1 of 20, at 700 tasks finished.

## The priority list is ordered by the number behind the GM's own names (2026-12-30, S3186, `rank_order`)

- **Weighed**: a further attempt after S2451, not enough because other: it built the number and left the list, whose last name put on stood first whatever it
  saves. **The cause**: the list was ordered by who wrote it last, the number being read above the crate that writes it.
- **Taken**: the order made at each write that puts a name on: the GM's own (marked, filed `PRIORITY=first`, or quoting him), the removals of refused steps, the rest by the number, what a
  name waits on ahead of it. `priority_asked`: `last` places by the number too, its quote not counting; a filing that must stay behind is held (`make pool-hold`).
- **Taken**: `first_at_every_wait` passes over a held name: by number, measurements held to a date would fill its 8 places.
- **Rejected**: the order made at each read: the first 8 names are read below the crate that knows a number, at every compile that waits. Follow-ups kept right
  behind their task: most of the list's head on 2026-12-30 was follow-ups that save little.
- **Taken**: of the notes judged again (S3625): Answers RN-058 with `stopped_bugfix_blocking`. Answers RN-058 with `rank_order`.
- **Rejected**: a report of when each piece of work the GM named was filed, worked, landed and live (RN-239, S3625): the GM asked that it not wait, and `make passed-over` lists what started
  before a weightier task. Their complaint that it does wait is open, as the third of `make complaints`, and is closed only by a number.
- **Reopens**: a name of the GM's found behind another's, or a task he named in words that carries neither quote, mark nor `PRIORITY=first` found low on the list.

## Labels carry weights the GM sets by a command, and the status line's rule is one of them (2026-12-30, S3177, `label_weighted`, `status_line_bug_next`)

- **Weighed**: a first attempt. The GM, 2026-12-30: "we could set things without needing to file a task or make a code change; we'd be assigning
  weights to labels". **The cause**: how early a kind of work comes stood in code, the status line's bugs in `status_line.rs` (S2852), so each such
  wish cost a task, a build and a landing.
- **Taken**: a weight multiplies the number of S2451, or is `next`, right behind `[blocking]` work: no multiple reaches a place ahead of the features
  ranked `first` and `make prioritize`'s names, where the status line's bugs stood. A label's bugs may weigh apart from its other tasks, which
  is what that rule was. Labels start in a settings file, and what a command sets is kept outside git, with who, when and his words.
- **Taken**: a task with no `labels` field is read by its title and files at each ranking, so a new label covers the tasks filed before it.
  Of 793 open tasks 7 are settled so and 11 name a label's thing only in passing, which are asked of a person.
- **Taken**: a title is read without its description. Titles hold no colon since the description became its own field, so the opening
  clause had come to take the description in. No open bug's place changes by it.
- **Rejected**: a weight that adds points: the same points would outweigh a small task's number and vanish beside a large saving's.
- **Rejected**: a weight for the classes, where the record names them: they give no number to multiply, and `next` alone acts there.
- **Reopens**: a weight set that did not move its tasks as `make labels` showed, or a wish of the GM about an order that no weight can say.

## A filing that names a cost is asked what it saves, and the open tasks were given theirs once (2026-12-31, S3189, `perf_by_benefit`)

- **Weighed**: a further attempt after S2451, not enough because nothing enforced the rule outside `[perf]` work: the number takes every task's saving, and only
  performance filings were asked for one. **The cause**: a filer writes the cost in the text, where no ranking reads it, and is asked nothing.
- **Taken**: any filing whose words give minutes, hours or tokens, or name a refused step of the builders, or whose type is Speed-up or Token-efficiency, is asked `BENEFIT=`.
  It asks 61 of the last 500, and all 6 that S2456 read a saving from by hand. `no:"<why>"` answers it, since 26 of the 30 asked by their words alone save nothing.
- **Taken**: a program's filing answers for itself: one that takes a builders' step out gives its row's minutes, and any other that saves says that the size is unknown.
  Left unasked, the watchdog's filing of a refused step carried no benefit though its row counts one.
- **Taken**: 26 open tasks of the two types and 10 others given a benefit by one reader, nearly all GUESS; the rows of refused steps named no open task.
- **Taken**: what came is compared by the look at this change, over 20 finished tasks, and not by a field each builder fills: S2456 found the builder's own word written
  before the work was live, and a question more in each hand-in costs every task.
- **Rejected**: the figure read from the text and written by the tool: it is mostly what a fault took and not what the task saves. A refused step's minutes alone are put
  in the line to run again, for the filer to let stand.
- **Rejected**: seconds asked too: `TASK_IS_ITS_OWN_FILE.speed_up_asked` asks of them already.
- **Measurements**: `measurements/2026-12-31/s3189-saving-asked/results.md`.
- **Reopens**: over 1 in 4 of the tasks that say a saving say over 3 times what came; or over half of 20 noes, read by another, are of tasks that save.

## The waits by kind are printed by `make queue`, and `make passed-over` weighs severity and tokens (2026-12-30, S3188, `perf_by_benefit`)

- **Weighed**: a further attempt after S2455, not enough because `make passed-over` came before severity (S2665) and the number (S2451) and read neither.
  **The cause**: S2451's marks had no command, so its trigger in `ident.json` asked for them by hand.
- **Taken**: `waits_by_kind.rs` prints them under `make queue`, the mark of 50 tasks being S2456's; S2451's two wait figures now name that command.
  In `passed_over/worth.rs` a critical bug weighs above any saving, and a `%/week` counts at the ratio of the number's points.
- **Rejected**: in `make pace`: its crate holds no reader of the task history, and its look is of finished tasks.
- **Rejected**: behind a flag: the 9 seconds it adds to `make queue` fall on a command no program calls.
- **Reopens**: `make queue` over 30 s, or a program found calling it often.

## A task that names a label's thing in passing carries the label only where its work changes what that thing shows (2026-12-30, S3204, `label_weighted`)

- **Weighed**: a first attempt at the tasks that S3177 left to a person. **The cause**: a title names the status line or `make ttt` as where a fault was seen,
  as an example or inside a figure, and its words do not say which.
- **Taken**: nine open tasks read: S3138 carries `ttt-report`, the other eight `none`; each reason stands in S3204's section. `make labels SWEEP=1` lists 0, from 9.
- **Taken**: S2133 carries `none` though its title says that the status line showed a wrong state: S1930 mended that half, and what is left is that nobody is sent back.
- **Rejected**: the label for every task that names the thing: the status line's bugs rank right behind `[blocking]` work, and S2133 would have gone there for a fault elsewhere.
- **Reopens**: a task of the nine found, when it is built, to change what the status line or a report shows.

## An overhaul's pieces wait for its trials with no hold set by hand (2026-12-31, 538 T14, `wait_never_passed`)

- **Weighed**: a first attempt at pieces let go before the trials end; 499 T41 made waits on a task or a time refusals. **The cause**: only a hold
  that the session sets, and lifts, kept the 13 pieces, and it let them go after a bad trial.
- **Taken**: the feature's phase is the wait. One reading (`karo_records::features::shape::rollout`), on `staging`, serves the ranking, the run list and
  the brief. A phase that does not read holds the piece.
- **Rejected**: a new condition of `make pool-hold ON=`: `CLEAR=1` lifts it, and so does a tree taken for the task.
- **Reopens**: a piece kept waiting after its rollout began, or let go before it.

## A task said to go first must stand on the priority list (2027-01-01, S3688, `priority_asked`)

- **Weighed**: a further attempt after 511 T22, S2287 and S3110, not enough because a case was left: the first speeds listed names alone, the others ask at a filing, and work already filed reached the list only where the session
  remembered it. **The cause**: nothing compared what the session says, or the GM asks, with the list.
- **Taken**: a Stop of the coordinating session is held where its final message says that a task goes first, or the GM asked for one by its id in the turn, and no list holds it
  (`promise/first.rs`). Answers RN-239 with `priority_asked`.
- **Taken**: a claim that names its task by words alone is held too, unless the list gained a name in the turn: no program can say which task is meant, and the session can. It is 7 of
  the 17 past cases, and the 3 sound messages of 37 that the rule would have stopped are all of this kind.
- **Taken**: the hold names the command and the session runs it: a program cannot tell a task the GM put off from one he asked for. One on hold is said with its hold's reason.
- **Rejected**: a finding of the watchdog's: it wakes the session over words that the session still has before it at its Stop.
- **Rejected**: the GM's words that name no task: of 17 such sentences in six days 4 meant a task to go first then, and each was listed at once.
- **Rejected**: every sentence that says `goes first` with no id: 31 messages in six days, nearly all general. A word that puts off or denies counts in its own clause alone.
- **Measurements**: `measurements/2027-01-01/s3688-named-first/results.md`.
- **Reopens**: a task of the GM's called first and found off the list, or over 3 passes a week by `make stop-pass RULE=first`.

## A saving is not divided by what its task costs, weighed again (2027-01-02, S974, `perf_by_benefit`)

- **Weighed**: a further attempt after S2456, not enough because its mark was passed: 51 savings stood unstarted, over its 40. The GM, 2026-12-16: "big savings for little effort is inherently a
  high-priority task" (RN-204, `F489/request.md`). Six ways of counting cost, by the kind's middle and by the true cost, replayed over three windows.
- **Taken**: the order stays. His aim is met by the 300 points of any saving and its size on top. A measurement that compares ways to save prices each, saving and effort, and files at once what saves much for
  little (question 10 of `docs/process/question-lists/measurements.md`); so filed it ranks next behind measurements.
- **Rejected**: an `[effort: ...]` field and an order by benefit for effort: minutes lost move by 1% or less in every window, even with the true cost, and ranking unsaid sizes last loses 181% more tokens in
  window 2. A field asked of every filing would buy nothing.
- **Measurements**: `measurements/2027-01-02/s974-saving-by-cost/results.md`.
- **Reopens**: over 40 savings left unstarted by the replay itself, not by `make queue`, whose count holds work that something other than the order keeps.
