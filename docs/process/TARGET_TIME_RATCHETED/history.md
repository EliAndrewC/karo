## A commit written `F<number>.T<m>:` is its task's (2027-01-01, S2815, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S1992, not enough because a case was left: a commit that leaves its task's file open and writes `F532.T26:` was no
  task's, so 532 T26 stood with 0 files and 0 lines and its compiling as needless (the look of 2026-12-29T10:23Z).
- **Taken**: `F<number>` before a subject's colon names the feature, as the bare number does.
- **Rejected**: the same in a subject with no colon: all of it is then read, and a filing as `F538.T37 filed by ...` would be counted as the task's work.
- **Reopens**: a finished task shown with no commit while a commit of `develop` names it.

## A build is named for the task it began for, and one left running is ended as its tree is released (2027-01-01, S3726, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble. **The cause**: `scripts/gates/placed/cargo` writes its line as the build ends and the writer
  names whoever holds the tree then; nothing ends a build at a release, so S3687's ran 30 minutes after its kill and stood at S3533.
- **Taken**: the script reads the tree's holder as it begins and hands it to `build_slot_phase` where the holder changed; every release sends
  TERM to the tree's placed cargo builds and their children (`builder_tree/left.rs`).
- **Rejected**: naming the begin's holder on every line: a bundle's second task, begun with `make task-start`, would be named as the first.
- **Rejected**: ending the build alone: a tree held anew by another road would still take the line.
- **Measurements**: `measurements/2027-01-01/s3726-left-builds/results.md`.
- **Reopens**: a build line that names a task the build did not begin for, or a build found running after its tree's release.

## A hold set by `make pool-hold` or `make run-stop` is logged, and the minutes between two builders leave it out (2027-01-01, S3764, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3573, not enough because a case was left: `held_off.rs` knew holds by `run-early` moves and `waits:`
  commits alone. **The cause**: the pool's log told a hold's lift and never its setting, so `waits.rs` had no start to read.
- **Taken**: `set_as`, through which each named hold is set, writes a `hold-set` line with the names, reason and what ends it; `waits.rs` leaves
  out each stretch from it to the `hold-lifted` line or the task's next brief, cut to the task's own gaps. A queue after the lift stays counted.
- **Rejected**: the times read from `pool-hold.json`: it keeps a hold's `utc` only while it stands.
- **Rejected**: the past holds dated from the session's calls: no log of the pool tells them.
- **Measurements**: `measurements/2027-01-01/s3764-hold-set/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a named hold stood, or a real wait under `held-off-min`.

## A hold of a whole feature or of a category is left out of the minutes between two builders, as a task's own is (2027-01-01, S3766, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3764, not enough because a case was left: it logged and read a task's own hold, and
  `category::set` wrote no line while `waits.rs` read a hold named `417` as no task. **The cause**: each kind of hold is set and read by its own code.
- **Taken**: `category::set` and `category::clear` write `hold-category-set`, with the open tasks covered, and `hold-category-lifted`;
  `waits.rs` reads a bare feature number as its every task, and ends each hold by its own lift.
- **Rejected**: the `hold-set` event for a category too: its other readers would take the covered tasks for tasks held or lifted by name.
- **Rejected**: pace asking which tasks a category takes: a task filed under the hold has had no builder, so the list at the setting is enough.
- **Measurements**: `measurements/2027-01-01/s3766-hold-kinds/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a category's or a whole feature's hold stood.

## A switch's hold of research or map work is told to the pool's log, so the minutes between two builders leave it out (2027-01-01, S3767, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3766, not enough because left by plan: it filed the two switches as `S3767`. **The cause**: `pace/waits.rs`
  reads only what a setter logs, and the switches' setters logged nothing.
- **Taken**: `category::switches_told`, asked by `lane setting-filed`, writes a set or lifted line where a switch's category differs from what
  the log last told.
- **Rejected**: a line written by each switch's own setter: two programs, one of them the project's, and a missed one would stay missed.
- **Rejected**: `pace` reading `switches.toml`: it holds the state in force, not since when each task was held.
- **Measurements**: `measurements/2027-01-01/s3767-switch-holds/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a switch's hold stood.

## Work laid onto `develop` past promotion is told beside the wait, and waits no longer from then (2027-01-02, S3778, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2464, not enough because a case was left: it read laid work for `make promotion-wait` and left the look's
  mean and its stretches. **The cause**: three readings of when a landing reached `develop`, two of which knew `moved` lines alone.
- **Taken**: `promotion.rs` and `stood.rs` ask `waited::held`. Paperwork laid is told as `laid`, in no wait and no stretch; a merge that brings
  `develop`'s work back is no change; only a `revert` line takes a change out.
  The mends of a fixed promotion leave the count too, so `compile-min-a-change` reads 1.2 where it read 1.0 (2026-12-31), its limit unchanged.
- **Rejected**: laid work counted with the seconds it took: many such would better the mean while promotion is stuck.
- **Measurements**: `measurements/2027-01-02/s3778-laid/results.md`.
- **Reopens**: a look whose longest waits name a landing that `develop` held before, or a change on neither side of the count.

## A hold for a task ends when the task's closing is laid onto `develop`, not at the next move (2027-01-02, S3787, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3778, not enough because left by plan: it filed `landed` of `held_off.rs` as `S3787`. **The cause**: each
  reading of when work reached `develop` knew `moved` lines alone.
- **Taken**: `waited::stood` lists what `develop` held and when, by moves, `laid` lines, the lane's own laying commits and moves by hand; `landed`
  asks it of every commit that closed the task, `make develop-fix` beside it, and passes over a closing taken out again.
- **Rejected**: `waited::held` here too: it tells of `staging`'s own line since one move, and a hold may wait days for a commit off that line.
- **Measurements**: `measurements/2027-01-02/s3787-laid-holds/results.md`: no hold had been told too long yet.
- **Reopens**: a look with a task told as held off past the time `develop` held what it waited for.

## The wait to `develop` has two limits, one for a promotion with a problem and one for none (2027-01-02, S3804, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble. The GM, 2027-01-02: "having some threshold that's like the average of the two doesn't really make
  sense." **The cause**: S1957 gave all changes one mean and one limit of 15, wide enough "to let a red run and the search after it pass", so it
  was too wide for a promotion with nothing wrong and too narrow for one with a fault.
- **Taken**: `wait-to-develop-no-problem-min` (limit 5) and `wait-to-develop-problem-min` (limit 10), each the median of its kind and each limit
  twice its own sum (GUESSES until a week has shown them). `promotions::with_a_problem` tells both this look and `make promotion-report` what a
  problem is.
- **Taken**: the old mean, `wait-to-develop-min`, stays in each row with no limit: the page shows it beside the looks before, and the 23 closed
  tasks filed to lower it and not yet judged are judged by it.
- **Rejected**: those 23 judged by the new figures: no look before has them, so each would be named to the reader as not fallen.
- **Rejected**: the 90th percentile or the mean: a few failed promotions in some hours make the one a single case, and one long standstill
  speaks for all in the other.
- **Rejected**: a promotion that never reached `develop` left out: what waited through it waited for its fault. It was over as the next began.
- **Measurements**: `measurements/2027-01-02/s3804-two-waits/results.md`.
- **Reopens**: a week of looks in which either limit is passed in most of them, or neither in any; or a wait named under the wrong kind.

## The time a task lay outside the designated work is left out of the minutes between two builders (2027-01-02, S3805, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3767, not enough because a case was left: S3764, S3766 and S3767 read holds alone. **The cause**: a
  designation keeps the runner from every task outside it as a hold does, and `waits.rs` knew nothing of it.
- **Taken**: `waits/outside.rs` reads when each designation stood and named what, by the pool's `designated` lines, and why a brief's work was in,
  by the brief's own word. What lay outside is told as held off until it was named, itself, by its feature or as what it came of.
- **Taken**: a task in by a mark or a complaint, whose time no log tells, stays counted as lost, so that no real wait is hidden.
- **Rejected**: the set asked of the queue crate: it is worked out as it stands now and stored nowhere, so it cannot tell a past time.
- **Rejected**: the record's own `parents` and `marks`: they go with the designation, and a brief before the gap tells the same.
- **Rejected**: the eight other reasons the ranking passes a task over for, built here: no look has met one that we know of (S3810).
- **Measurements**: `measurements/2027-01-02/s3805-outside/results.md`: the look of 06:24Z reads 46.1 min a task where it read 190.2.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes outside a designation, or a member's wait under `held-off-min`.

## What promotion compiles for a change has two limits, one with a problem and one without (2027-01-02, S3806, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3804, not enough because left by plan: it parted the wait and filed the compiling as `S3806`. **The
  cause**: S1957 divided all of promotion's builds, red runs with them, by all changes with Rust that arrived, and held that to 1.4, a run's need with no red.
- **Taken**: `compile-no-problem-min-a-change` (limit 1.4), over the changes that such promotions carried, and `compile-problem-min-a-change`
  (limit 2), over those that waited through one with a problem in those hours. A change that met both is in both: both compiled it.
- **Taken**: the one figure, `compile-min-a-change`, stays in each row and on the page with no limit, and the closed tasks filed to lower it are judged by it.
- **Rejected**: each change put under one kind, as its wait is: a promotion without a problem then carries changes of the other kind, whose
  compiling falls on those that are left: 40 minutes on none, where it carried 62 (2026-12-28T12:24Z).
- **Rejected**: a red promotion's minutes over what it carried: 43 of 115 never reached `develop`, and compiled for changes all the same.
- **Rejected**: one figure kept, as too few changes: of 41 looks, 1 had under 5 in the one kind and 5 in the other.
- **Measurements**: `measurements/2027-01-02/s3806-two-compiles/results.md`.
- **Reopens**: a week of looks in which either limit is passed in most of them, or neither in any.
