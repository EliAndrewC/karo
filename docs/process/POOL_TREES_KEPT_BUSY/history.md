## A hold written while a sweep was filling its trees (2026-12-28, S1955, `too_early_held_off`)

- **Weighed**: a further attempt after 499 T73, not enough because of a plain bug: S1751's one ranking for a sweep did not watch the lane's log,
  where the hold is written. On 2026-12-26 S1929's hold was written between two picks of a sweep, and the second gave it a builder, who
  stopped for the same reason. The hold written before the report's steps are taken, the whole log watched, or the tasks held off compared.
- **Rejected**: the hold written sooner: it was in the log before the pick that ignored it, and a task whose end is unread is held back anyway.
  The whole log watched: each start writes there, so each pick would rank afresh, as before S1751.
- **Taken**: the tasks held off compared at each pick (`policy/sweep.rs`), so a hold lifted or lapsed counts at the next pick too.
- **Reopens**: a task started again within 10 minutes (a GUESS) of its hold, the hold not lifted and the task unchanged.

## A folded note lifted a hold (2026-12-28, S2446, `too_early_held_off`)

- **Weighed**: a further attempt after S163, not enough because of a plain bug: it took any change of the task's file for a mended reason, a
  note folded into it too. S2349's hold to the 29th ended after 38 minutes so (2026-12-28). Its S2374 case was S1999's, not yet on `develop`.
  The folded notes left out of what is compared, against a text change lifting only a hold that names nothing.
- **Rejected**: the latter: a named wait is mended by a new plan or kind too, as S163 meant.
- **Taken**: `too_early_held_off` as it now reads, and a builder told never to wait out a landing.
- **Reopens**: a task briefed again before what its hold names, after a change that was a note alone, or a hold a filed note should have lifted.


## A hold dated before its own builder's brief (2026-12-28, S2717, `too_early_held_off`)

- **Weighed**: a further attempt after S1955, S1805 and S2446, not enough because of a plain bug: S1805 ends a hold by any later brief, and the runner
  dated a hold by its pass's start, so 4 of 89 holds stood before the brief of the builder that made them (S1917, S1929, S2031, 529 T16; measured
  2026-12-28, the lane's and the pool's logs joined). All four were of 2026-12-26, before S1805; from then on such a hold would have held nothing.
- **Taken**: `held` in `lane_dispatch`'s `dispatch/run/early.rs` dates a hold when it writes it.
- **Rejected**: the brief that made the hold told apart by the reader. The queue and `make pace` both read holds, and one task can have two briefs a minute apart.
- **Reopens**: a `run-early` move dated before the `builder-ended` line of the builder whose report made it.

## A wait that named a task by its number alone (2026-12-29, 532 T76, `too_early_held_off`)

- **Weighed**: a further attempt after S1610, whose `Reopens` came true, not enough because of a plain bug: a `T<n>` was read only after a
  feature's number. Four stops of 2026-12-29 on the lane's log wrote `until T<n> lands`: 532 T25, T23 and T44 got no hold and were
  briefed again before the work was on `develop`; 532 T47, stopped before building, was held four hours with its landings lost. The bare
  number read as the stopped task's own feature's, or builders told to write the feature's number.
- **Rejected**: telling them: every builder would read one more line, for a form that can mean only one thing.
- **Taken**: `listed` in `lane_dispatch`'s `dispatch/run/early.rs` begins from the stopped task's feature. A standalone task has no `T<n>`, so
  one in its report is still not read.
- **Reopens**: a hold on a task of the stopped task's feature where its report meant another feature's.

## A soft cap's pause that outlasted its week (2026-12-29, S916, `pause_silences`, `soft_cap_starts_nothing`)

- **Weighed**: a first attempt at this trouble, which 477 T401 left aside and filed (`history/02.md`): the pause lifted by the cap alone,
  against the end of its week too. Past it the figure is last week's, and the hook's own wind-down stops.
- **Rejected**: lifting on the new week's reading: a session has to have read one first, where the recorded time needs nobody.
- **Taken**: the week's end recorded with the pause, which stands no more past it for any reader; the next Stop takes it out and says so.
  A pause of before this has none recorded and lifts as it did. The runner's pause was said once for good under a run list, so with the
  first week's lifted the second week to reach the cap would have paused nothing: it is said once a week there too.
- **Reopens**: a soft cap's pause lifted while the week of its figure still ran and its account's cap stood at or under the figure.

## A day named in a title held nothing, and the tree stood after it (2026-12-29, S2934, `day_held_at_filing`, `too_early_held_off`)

- **Weighed**: the GM, 2026-12-29: "why do I see waiting: light1?". S2931 was filed with "this waits till 2027-01-01" in its title and handed out the same
  day; its builder stopped in 29 s and its task was held off as it should be, but its tree, nothing changed in it, stood held until a hand freed it 5
  minutes later. A first attempt at both: `(waits: <time>)` was there to be written, and no filing was asked for it; `too_early_held_off` held the
  task and said nothing of its tree, which most builders freed themselves. Measured 2026-12-29 (git, each title filed since 2026-12-01, by its UTC day):
  21 of 2,789 filings would have been asked, 4 of them waiting for a day (S2931, S2723, S1199, S1978).
- **Taken**: `NOT_BEFORE=` at the filing, and the runner frees the unchanged tree as it holds the task off.
- **Rejected**: the clause written from the title's words by itself: which hour a day begins at, and whether the title means a wait at all, is the
  filer's to say. A tree freed though its report asks the session something: the answer is taken up in that tree.
- **Reopens**: a task whose title says it waits for a day handed out before it, or a tree held with nothing changed in it while its task's hold stands and
  its report asks nothing.

## Every hold lifted by a command that named none (2026-12-29, S2942, `decision_clears`)

- **Weighed**: a further attempt after 498 T08, whose `Reopens` came true, not enough because of a plain bug: a lift took an empty list for every
  hold, so a caller whose list came out empty lifted all. `make designate DROP=... GM=...` did at 20:19:48Z on 2026-12-29, and the runner briefed
  S2878 and S2723 within the minute. Three lifts read a list so (the hold's, a `SCHED_OK` pass's, a stopped builder's), and `CLEAR=1 TASKS=""`
  too. Beside it each writer took a file it could not read for an empty one and wrote that back.
- **Taken**: a lift of no names lifts none; lifting every one is a call of its own, `make pool-hold CLEAR=1`'s alone. No write is made over a hold file
  that cannot be read, and the command says so. Each lift is a `hold-lifted` line of the pool's log, its tasks and what lifted them.
- **Rejected**: a check at `make designate` alone: the next caller with an empty list would do the same.
- **Reopens**: a hold gone from the file with no `hold-lifted` line, or one lifted by a command that did not name it.

## Tasks the GM names started past the soft cap (2026-12-30, S3088, `soft_cap_starts_nothing`)

- **Weighed**: the GM, 2026-12-30: "are you able to tell the scheduler to start individual tasks even if we're above the threshold?". A first attempt
  at this. By hand it took a hold on all else that could start, the pause lifted, the briefs waited for and the pause set again (S3083 to
  S3085, 16:11Z that day); while the pause was lifted, one hold forgotten was a task started over the cap.
- **Taken**: the names kept in the pause's own record, so they end with it, and the runner's walk takes them as it takes a repair.
- **Rejected**: holding the rest and lifting the pause by one command: a kill between its steps leaves the pool open or the holds standing. A
  mark on `make prioritize`: that list orders work and names many tasks, none of which the GM meant to start over the cap.
- **Reopens**: a task started under the soft cap's pause that was neither named nor a repair, or a named one that could start and did not.

## A named task the lane's hold kept back (2026-12-30, S3075, `soft_cap_starts_nothing`)

- **Weighed**: a further attempt at S3088's trouble, its `Reopens` case come true: S3101, named under the soft cap's pause, did not start, nor
  did two repairs, since the lane's hold beside the pause read as a wind-down. S3088's tests had no hold in them.
- **Taken**: `LANE_HOLD_RELEASED.wind_down_parks` leaves the soft cap's pause out; the flow's tests put the hold, the pause, a named task and a repair together.
  A repair whose runner died before its builder's start is briefed again under the pause too, which until now only a named task was.
- **Reopens**: S3088's, still.

## Who adds to the designated work (2026-12-30, `designated_for_a_goal`)

- **Weighed**: a helper added S3133, a fix that came of F533.T01, and the session filed that as a fault (S3135). The GM: "I am okay with things joining
  my list without my say-so if they are that kind of fix", and "I don't need to sign off on every task when we are below our usage cap. I only need to
  when we are above our usage cap."
- **Taken**: below the soft cap, follow-ups and fixes are added without asking; above it the GM names each task (`soft_cap_starts_nothing`). S3135 withdrawn.
- **Rejected**: `make designate ADD=` refused without the GM's words.
- **Reopens**: a task added below the cap that the GM did not want.

## A held-off task's tree with nothing changed in it is freed though its report asks the session something (2026-12-30, S3194, `too_early_held_off`)

- **Weighed**: a further attempt after S2934, not enough because it kept the tree for a report that asks: `standalone-S3182.md` asked for a claims round,
  so light1 stayed held with nothing in it while its task waited for 532 T28. **The cause**: `ended` in `dispatch/run.rs` freed only where nothing was owed. The reading of
  `NOT met` the task guessed at was not it: S3182's `run-early` move had no `built` field (`lane.jsonl`, 2026-12-31T03:30:00Z).
- **Taken**: the tree is asked whatever the report says or asks. The ask still wakes the session, from the report and the lane's log, and both
  outlive the tree.
- **Rejected**: the STATE's words read otherwise: they were read rightly. S2934's exception kept for the answer to be taken up in the tree: an unchanged tree holds nothing a new one lacks.
- **Reopens**: a session or a builder that needed something of a tree so freed.

## An empty place is said to have no task only where a pick found it open (2026-12-30, S2725, `empty_place_logged`)

- **Weighed**: a further attempt after S2605, S2641 and S1815, not enough because S2605's figure read 31 stretches as designated work run dry
  with nobody told, by the reason S1815's line gave. **The cause**: the pass picks, goes on with its notices for up to a minute, then counts
  the empty places; a builder that hands in meanwhile leaves one the pick never saw, and it was given the pick's reason.
- **Taken**: the places open at the last pick are counted with it, and one freed since is logged as that. `designated_short_said` stands: in
  all 31 enough tasks could start, so its silence was right.
- **Rejected**: a wake whenever a pass picks nothing: it would have woken the session 31 times for places the next pass filled.
- **Rejected**: the line left out for a freed place: one that stays empty would then be on no log.
- **Measurements**: `measurements/2026-12-30/s2725-false-reason/results.md`.
- **Reopens**: an untold stretch by `untold.sh` there, or a place empty past five minutes (a GUESS) as freed since the last pick.

## A new critical bug joins the designated work by itself (2026-12-31, S3220, `designated_only`)

- **Weighed**: a first attempt at bugs that are no showstopper; 531 T01 took in showstoppers alone and `status_line_bug_next` those of one label.
  The GM, 2026-12-30, asked that "bugs that we find or things that need to be fixed that are important, will be automatically designated".
  **The cause**: a filing's severity was read by nothing that decides what is in.
- **Taken**: each new bug is written down at its filing and its severity read at each ranking, so one raised or lowered since moves on or off.
  Critical ones join; major ones only at `make tiers SET=designated-bugs=major`, since 42 of the two were filed in three days and 25 finished,
  more filed than finished on each.
- **Rejected**: the severity stored at the filing: a change of it is an edit of the task's file, which no command sees. Bugs that stood before
  the designation taken in: only new ones were asked for.
- **Measurements**: `measurements/2026-12-31/s3220-bugs-filed/results.md`.
- **Reopens**: a critical bug filed under a designation and left outside it, or as many critical and major bugs finished as filed over three days.

## Two projects worked at once by the factory's scheduler (2026-12-31, F532.T31, `two_projects_one_scheduler`)

- **Weighed**: a first attempt at this trouble. **The cause**: each project's runner knew its own queue and count alone, so two could only be
  worked in turns.
- **Taken**: the factory's runner chooses the project for each free place and has the other's builder started by a command run there, since
  a process reads a project's names and settings once, from its tree.
- **Rejected**: each runner starting its own under a shared count: neither would know whether the other has work ready.
- **Rejected**: the other project's queue read inside the factory's runner: it would be read by the factory's names and settings.
- **Reopens**: builders of both past the one recorded count, or a place empty over 5 minutes (a GUESS) while the other project has work ready.

## The other project's runner starts its own builders while the factory's cannot (2026-12-31, F532.T32, `two_projects_one_scheduler`)

- **Weighed**: a first attempt at this trouble, which the entry of F532.T31 left. **The cause**: whether the factory's runner starts the other
  project's builders was read from a setting alone, so with that runner stopped or wound down nobody started them.
- **Taken**: the other project's runner asks whether the factory's lives and is not wound down, and starts its own builders where not. A pause
  of the factory's pool still holds both. As the factory's runner stops, it leaves a start under way over there to end by itself.
- **Rejected**: a wait before the other's runner takes over: the count is one for both, so the two overlap by one start at most.
- **Reopens**: a stretch over 5 minutes (a GUESS) in which one project's stopped runner, red or hold left the other with work and no start.

## Two tasks overlap by one package of any language, as `build.toml` marks it (2026-12-31, S3263, `overlap_by_crate`)

- **Weighed**: a first attempt at this trouble. **The cause**: the rule spelled out `rust/`, `Cargo.toml` and `.rs`, so two tasks on one
  package of a project in another language were handed out together.
- **Taken**: packages and code are asked of the project's settings; a page or data beside the code still overlaps as written.
- **Rejected**: a package at the tree's top holding every path under it: one task on its code would hold back every page.
- **Rejected**: a dotted module name read as its package: in prose it looks like a file's name or a sentence's end.
- **Measurements**: `measurements/2026-12-31/s3263-one-package/starts.py`.
- **Reopens**: two builders on one package at once, or a task held back by a path to no code of a package at the top.

## Out of work, the session is told once and checks each goal of the GM's (2026-12-31, S3310, `out_of_work_checked`)

- **Weighed**: a further attempt after 489 T73, S2605 and 531 T02, not enough because the rule was too loose: the lines of the first two told that work
  ran short, as news for the GM, and asked for no check; the third left a designation's empty places unsaid. Its trouble, wakes over places meant to be empty,
  stays away since the line comes once, as the GM asked with a designation standing. The GM: "you should get signaled by the watchdog not constantly, but even just one time". **The cause**: nothing on disk held
  what the work was for, so an empty queue read as work done.
- **Taken**: a line to the session itself, past the desk, that names a checklist; the goals in a file of their own; `designated_short_said` and
  `dry_list_said` wait for the check where it is owed, and end with what it found.
- **Rejected**: the goals in the designated work's record: it ends with the week, and `WORK=` sets it anew. `make designate GOAL=` as their home:
  its words are what tasks are searched by.
- **Rejected**: a part said again after every filling of the places: 12 wakes from 04:52Z to 15:25Z on 2026-12-31, against two by the rule as taken.
- **Rejected**: those two held whenever no check was answered: with some tasks to start, but fewer than the places, none is asked for, and the GM would
  hear nothing. S2605's notice before a place stands empty goes at once as before.
- **Measurements**: `measurements/2026-12-31/s3310-out-of-work/results.md`.
- **Reopens**: a goal found unreached by the GM with nothing at work, or more than one wake with no builder started between.

## The check of the goals is asked where the session starts the builders too (2026-12-31, S3320, `out_of_work_checked`)

- **Weighed**: a further attempt after S3310, not enough because a case was left: its line came from the runner's sweep past the point where that
  sweep turns back at `run-dispatch` = `session`. **The cause**: the ask was made part of starting builders, though the work runs out whoever starts them.
- **Taken**: the runner, which sweeps at either setting, asks at both by one rule. At `session` it counts no held tree whose builder is gone,
  since nobody there reads the ends of the runner's own; and a stopped task the session can brief again is work that can start.
- **Rejected**: the goals named by the Stop hook: it speaks at a turn's end alone, and a session with nothing at work ends no turn; it would also need
  the once-only memory a second time.
- **Rejected**: the notices for the GM (`dry_list_said`, `designated_short_said`) at `session` too: they are about the runner's own starts.
- **Measurements**: `measurements/2026-12-31/s3320-session-asked/twice.sh`.
- **Reopens**: at `session`, the work run out for over 10 minutes with no `run-out` move, or more than one wake with no builder at work between.

## A task built on an open one, its need said in words alone (2026-12-31, S3364, `need_held_at_filing`)

- **Weighed**: a first attempt; S2934 did the same for a day. F534.T09, "Built after the promotion report, whose parts it uses", was filed with no wait
  while that report's task S3354 was open: its builder stopped in 2 minutes. Six builders stopped so since 2026-12-17 (`asked.py`).
- **Taken**: `make task-add` asks for `WAITS=`, by words of need beside an open task's id, and by a sentence that opens on what the task is built on and
  names no task, since T09's own text held no id. `no` in `WAITS=` is the answer that it can start.
- **Rejected**: every `after`, `until` and `waits on` beside an open task: 40 of 3,273 filings asked, about half wrongly. The narrower words ask 22, 4 wrongly.
- **Rejected**: the wait written from the words by itself: whether a mention is a need is the filer's to say.
- **Measurements**: `measurements/2026-12-31/s3364-need-unsaid/results.md`.
- **Reopens**: a builder stopped for a task that its own task's words said it is built on, or more than half of those asked waiting for nothing.
