## The closing half of a task put first (2026-12-25, S1717)

- **Weighed**: a listed task's closing half at the task's place in the list, against ahead of every listed task not begun.
- **Taken**: ahead (`closing_half_ahead`), in the one ranking; two closing halves keep the list's order.
- **Rejected**: the runner starting it as the build half ends (527 T09's reason: a second order beside the ranking); ahead for an unlisted
  task too, which nobody put first.
- **Reopens**: a task put first that waits for a tree behind closing halves alone.

## One ranking a sweep, and one reading of the logs a command (2026-12-25, S1751, S1768)

- **Weighed**: a ranking for each pick of the runner's sweep, against one for the whole sweep; and each part of `make builder-next` reading
  the lane's and the pool's logs for itself, against one reading shared.
- **Taken**: the sweep's first ranking serves its later picks, made again where work moved and past 60 s (S1751); one reading a command
  (S1768), which the lane's step before the ranking shares unless it wrote to the logs (S1810, 2026-12-26; figures in
  `docs/process/audits/ranking-asks-refs-once.md`). The order is `one_ranking`'s, unchanged.
- **Measurements**: `make builder-next` took 126 s of processor before S1751. On the kept build that holds both, at a load of 22 to 28, a
  median 4.0 s wall, and `make builder-brief` by hand 4.1 s; one run of five of each passed 5 s (S1790, 2026-12-25, `time`).
- **Rejected**: a reading kept between runs: `docs/process/audits/declined-pool-idle-ranking-parts.md` declined it for the Stop.
- **Reopens**: a median `make builder-next` past 5 s on a kept build at such a load.

## A moved task's class, read by one reader (2026-12-26, S1223)

- **Weighed**: a further attempt after 461 T222 and 489 T05, not enough because a plain bug: each taught one of two readers one more form
  of a moved task's old reference. The move's words added to the `[perf]` reader's pattern, against one reader for all the class tags.
- **Taken**: one reader, `l7r_records::features::line_tags`, which passes over the reference in either form and wherever it stands among the
  tags, since a task's own file is read with its fields first. `rank_order` is unchanged.
- **Rejected**: the pattern widened alone: the next form of a line would again reach one reader and not the other.
- **Reopens**: a moved task found ranked below its class.

## A fix whose steps say "measure first" is no measurement (2026-12-26, S1339)

- **Weighed**: the kind tag settling the whole reading of a line as a measurement, or only the words `measure first` and `first measure`,
  which were looked for anywhere in it.
- **Taken**: those words alone, in the one reader, `l7r_lane_facts::builder_brief::measurement`: a line with a kind tag is not a measurement
  for holding them. `rank_order` is unchanged.
- **Rejected**: the tag settling an opening `measure` too: a measurement carries the kind of the change it leads to, so it would be ranked
  and briefed as a fix.
- **Measurements**: of 2,373 archived task lines with a kind tag, 8 hold the words, each as a first step of other work; 15 open on
  `measure`, 12 of them tagged `local`, `speed` or `mechanism` (2026-12-26, `git grep` of the box lines under `specs/`, each match read).
- **Reopens**: a measurement tagged with a kind that is briefed as a fix because only those words said what it was.

## Designated work in the ranking's own order (2026-12-27, 531 T01, `rank_order`)

- **Weighed**: the members of `make designate` handed out in the order named, as `make pool-run` does, against the ranking's.
- **Rejected**: the order named: the GM settled that priorities still set the order within the set.
- **Taken**: `rank_order` orders them, `make prioritize`'s names first; what `LAST=` named waits until no other member is left to do but a held
  one and what waits on it. Which tasks are in is `POOL_TREES_KEPT_BUSY.designated_only`'s, since this decision is of the order alone (528 T51).
- **Reopens**: a last one handed out while another member could still be done, or kept waiting by a held one.

## 2026-12-27: the policy's file is TOML and holds no class (503 T70)

- **Weighed**: his three classes written in the file as they stood, or left out, since the default ranks them so.
- **Taken**: left out: `policy_record` holds what differs from the default, a table a class. His words for each class, and for ranking
  `perf` by its benefit, are in `F503/rulings-2026-12-27.md`; the order is unchanged.
- **Reopens**: his word for another order, which names every class in the file.

## Tasks the session starts by name: held to the pick, or to a reason (2026-12-27, S2203, `departure_refused`)

- **Weighed**: each task of `make builders-start` ranked, with a `SCHED_OK` for each, or one `REASON=` for the ask.
- **Rejected**: ranked: the pick moves with each start, so the session's script read each refusal and wrote the pick it named into the
  next try, a ground no one had thought about.
- **Taken**: a further attempt after 511 T23, not enough because its escape is written for one start, and a set of twelve was answered by a
  script: one reason for the ask, kept with its tasks in the lane's log as a `run-named` move.
- **Reopens**: work the GM named critical left waiting while tasks so started ran; once (a GUESS).

## What the GM called out goes first by itself (2026-12-28, S2287, `priority_asked`, `rank_order`)

- **Weighed**: a further attempt after 511 T22, 528 T73, 501 T23, 511 T23 and S2203, not enough because each rule was too loose or not enforced: the first refused
  `no` only where the quoted words call the task a priority, nothing refused an untagged task under the second, and the third put his named
  first behind blocking work for `first` features alone; the last two guard a start against
  passing the pick, and a task never put first is no pick. This takes out the part of 491 T01's and 477 T626's order that stood a priority
  ahead of `[blocking]`. The GM, 2026-12-28 (S2287's title): what he noticed enough to call out goes to the front, but for a showstopper.
- **Taken**: `priority_asked` refuses `no` for any quoted words or named message of his of the last 7 days, and `make queue` names what stands
  behind. `rank_order` puts `[blocking]` work before the priority's names, which stood before it, under a run list too, as the GM ruled on
  2026-12-21 (501's request).
- **Rejected**: every citation of his with a date (`the GM, 2026-12-25`): it mostly names a ruling the work rests on. A place given by the
  tool without asking: it cannot tell what he put off. `[detection]` before the names too: he excepted showstoppers alone.
- **Reopens**: a task he called out found behind other work with no word of his that puts it off.

## The queue's order weighed on past filings (2026-12-28, S2456, before S2451 builds one)

- **Weighed**: the queue of 2026-12-25 to 28 replayed in the order that stands, by number, by saving over cost, and with each idea of the GM's of that morning
  taken off or added (`measurements/2026-12-28/s2456-order-weighed/results.md`). No rule changes here.
- **Taken**: for S2451 to build, five classes, each by number: blocking work and the GM's names; bugs that happened and did harm unseen; every task that
  says it saves time, whatever its size; other bugs that happened; the rest. A filing that names a cost in minutes is asked whether it saves them.
- **Rejected**: a part for the size of a saving, for age, for type, for tokens or for the task's own cost. None lowered the minutes lost by 10%, and age raised
  them. The size said at filing hardly follows what came (rank correlation 0.27).
- **Reopens**: over 40 tasks that save time standing unstarted (a GUESS), when their size begins to matter; or, 700 tasks finished under it, more than 1 in 20 of them
  waiting over 50 tasks, or serious bugs waiting over 10 at the middle.

## A bug's severity answers whether it is blocking (2026-12-28, S2665, `perf_by_benefit`)

- **Weighed**: a further attempt after 501 T23, not enough because other: its question asked a bug's filer for a place in the order, and the
  GM on 2026-12-28 wants what happened told, with no question added. `BLOCKING=` kept beside the severity, or answered by it.
- **Taken**: `perf_by_benefit` as it now reads. A showstopper is written `[blocking]`; `BLOCKING=1` and `PERF=1` are taken of any bug that gives
  them, and `stopped_bugfix_blocking` still lifts one that names a stopped lane, runner or landing (461 T228, T248).
- **Rejected**: both asked: two answers to one question, which could disagree.
- **Reopens**: a bug that stopped the lane or a runner found filed as less than a showstopper and ranked behind other work.

## A bug of the status line comes right after the showstoppers (2026-12-29, S2852, `status_line_bug_next`)

- **Weighed**: the GM, 2026-12-29: "the status line is a key part of how I interact with the system. So, bugs in that should be treated as ...
  not showstopper, but they are right below that, and always worked even when the scheduler is being run in restricted mode". A first attempt: a tag the filer gives, or the task's line read; the files, or the title too.
- **Taken**: the line read at each ranking, so a task that stands already is ranked by it too. Of the 12 `[bugfix]` tasks that named the status
  line or its files on 2026-12-29, open and closed, it takes 9, all the line's own bugs (7 by the opening clause, 2 by a file), and leaves 3 of
  other things.
- **Rejected**: every file the status line reads: the lane's log and the pool's record serve many others. The bugs already open when a
  designation is set are named by `make designate` and not taken in, as showstoppers are.
- **Reopens**: a bug of the status line found ranked behind other work, or work on another thing found ranked as one.

## `PRIORITY=no` is held against the description and the details too (2026-12-30, S3110, `priority_asked`)

- **Weighed**: a first attempt: no task was lost by it. A filing's words now part into title, description and details
  (`TASK_IS_ITS_OWN_FILE.three_parts`), and the GM's words mostly go to the details, where the question did not look; the plan review of S3110 found it.
- **Taken**: the three are read together at filing.
- **Rejected**: the same in `make queue`, which names what he called out behind other work: it reads a task's line, title and description, and
  the filing has asked already.
- **Reopens**: a task he called urgent filed with no place on the list.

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
