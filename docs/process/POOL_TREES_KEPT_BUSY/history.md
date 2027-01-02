## An agent file karo gains later is linked in each listed project as the running build moves (2027-01-01, S3421, `runner_dispatches`)

- **Weighed**: a further attempt after S3351, not enough because a case was left: it linked what there was at `make project-add`, and the map
  project and the sample each lacked 5 later agents. **The cause**: links are made once, one a file, while karo goes on gaining files.
- **Taken**: each move of the running build, and `make project-add` run again, links what both branches lack. The commits need no tree and
  both branches move in one step. The coordinator's tree, where reviewers start, takes `develop` then, unless it holds work. A promotion goes on over such a commit as over a filing.
- **Taken**: the lane start that the same move asks (S3556) is let past the check for make, which had refused every one of 84; S3319 met
  that refusal at another command, and no other script starts one so.
- **Rejected**: one link to the whole folder: S3351's reason stands, a project has agents of its own beside them.
- **Rejected**: a link taken away where karo drops its file: a step back of the running build would want it again.
- **Rejected**: the links on `staging` alone: a builder's tree starts at `develop`, and a quiet project promotes nothing.
- **Measurements**: `measurements/2027-01-01/s3421-later-links/results.md`.
- **Reopens**: an agent ended with `--agent not found` in a listed project for a file the running build holds.

## A move of `staging` has git list what moved alone (2027-01-01, S3579, `runner_dispatches`)

- **Weighed**: a further attempt after S3558, not enough because a case was left: it kept the pages a pick reads, and each move still started some 17 programs of git, two of them through whole folders of the tree.
  **The cause**: an answer kept by a branch's tip ends at every hand-in, though that moves one file or two.
- **Taken**: the listing of the specs made of the last one by `git diff-tree`, the whole listed only where git gives no such answer.
- **Taken**: the crates looked for in the top folders that may hold code alone, 5,000 or so of 21,243 files.
- **Taken**: the folders of features, and what a commit holds under a name, read from the one `git cat-file --batch` of a reading.
- **Taken**: no `git log` for a setting whose text is `staging`'s own, and no `merge-base` where the tree adds no make target.
- **Rejected**: the listing of a commit asked by its id made of another commit's: the runner asks by the branch, and no such program was in the trace.
- **Rejected**: the refs read from git's own files in place of `for-each-ref`, 3 programs a move: it is the look that tells whether anything moved, and some 8 ms.
- **Measurements**: `measurements/2027-01-01/s3579-gits-a-move/results.md`: 206 programs to 122 in twelve moves, git's processor time a third less, the answers the same.
- **Reopens**: a task briefed or held by the runner that a command's own ranking, over the same records, would have otherwise.

## A category given blank is refused, as an empty list of tasks is (2027-01-01, S3484, `decision_clears`)

- **Weighed**: a further attempt after S2942, not enough because a case was left: it looked at the origin of `TASKS=` alone. **The cause**:
  a word given blank is read as a word not given, so `make pool-hold CLEAR=1 CATEGORY=` lifted every hold (`an_empty_category_lifts_nothing`).
- **Taken**: `pool_hold.rs` refuses a blank `CATEGORY=` by its origin, before any lift, hold or listing.
- **Rejected**: a refusal beside `CLEAR=1` alone: a hold or listing with a blank category is a mistake too.
- **Reopens**: a hold lifted by a command whose words naming what to lift came out blank.

## A builder cut short is not one that stopped too early (2027-01-01, S2744, `too_early_held_off`)

- **Weighed**: a further attempt after S1916, not enough because of a left case: it briefs a capped builder again, but the hold is read
  first and `resume` is never asked. **The cause**: the hold was read from the words `stopped before building` alone, which a builder
  the context cap stopped writes of work it had begun (532 T23, 2026-12-29; 535 T04, 2026-12-31, each held four hours).
- **Taken**: `early::cut_short`: at the context cap, or with no time named, a handoff and work outside `specs/`; a landing or the GM's
  word named still holds. Its end owes another builder though its report asks nothing. The builders' page asks a time of true waits only.
- **Rejected**: a handoff alone: every stop before building leaves a notes file. Any change in the tree: every builder writes a line
  in its task's file under `specs/` before its first edit.
- **Reopens**: a builder cut short that is held off, or one that stopped too early briefed again at once.

## A task with no rank is not started in the way of a feature ranked first (2027-01-01, S3617, `overlap_by_decision`)

- **Weighed**: a further attempt after S958, not enough because a case was left: it holds a task apart from trees at work alone, and nothing
  from the ranked task that waits for one of those. **The cause**: a free place goes to the best task that can start, and the ranking says nothing of the
  next one's paths, so lower tasks took them one after another while it waited.
- **Taken**: an unranked task is passed over while it overlaps a ranked feature's task that is ready, or that waits on work under way
  alone. One behind a task not begun, a time, a hold, or a tree that itself waits keeps nothing clear, so no two wait for each other.
- **Taken**: a name of `make prioritize` has a rank only where the GM's words put it there. S3610, one of the two seen in the way, was the 55th
  of its hundred, placed by its number.
- **Rejected**: the two tasks' lengths compared: none is known at the pick, and of two at work the earlier ended first in 49% of 3,708 pairs.
- **Rejected**: a place kept empty for the ranked task: only the paths are wanted, and any other task may take the place.
- **Measurements**: `measurements/2027-01-01/s3617-clear-way/results.md`.
- **Reopens**: builders' places empty for this rule in more than a tenth of the lane log's lines on empty places, or a ranked task behind a later start.

## A wish of the GM's left outside the designated work is said once (2027-01-01, S3480, `wishes_outside_said`)

- **Weighed**: a further attempt after S2287 (`BUILDER_SCHEDULING_POLICY.priority_asked`), not enough because a case was left: it puts what the GM called out first among the
  tasks handed out, and a designation hands out none outside it. After 531 T02 (`COORDINATOR_KEPT_AWAKE`), which stopped the wakes over work outside the set, and the word of a
  wish forgotten there with them: this says each once ever, after two days, several in a line. After S2455 (`GM_ESCALATIONS_FILTERED`), a count, which puts no task before the session. `designated_for_a_goal` names a later task that serves the designation's goal, and no other. **The cause**: S2510,
  filed 2026-12-28, and S1222, filed 2026-12-23, were in no designation, and no reader looked at what stood outside one.
- **Taken**: a task came of the GM's words where its file has a `purpose`, which a filing of theirs is asked for, or where its text quotes them, names a day they spoke or says what they asked, or where a note of theirs waits on it; never one that a program of ours filed (`watch`). The two cases had
  no `purpose`, and the reader of fresh priorities (`called_out.rs`) finds neither.
  Read over `staging` on 2027-01-01: 51 such tasks stood, 2 of them no wish (S1050, S985); the 31 others that name the GM or a note of theirs (`RN-<n>`) were read, and ask nothing in their name. Only the GM's own words stand in quotation marks; a purpose or title is marked `not their words`.
- **Taken**: the answer is a designation, a hold, which names its reason and its end, or a withdrawal: no new place for a reason.
- **Rejected**: said again until answered: each wake costs the session a turn, and the listing and the review's count stay.
- **Rejected**: the same under a run list: each filing is held until its end, so nothing stands unheld there.
- **Reopens**: the GM asking a second time for a task that stood outside the designated work, or over half of those named being no wish.

## Two tasks that only serve one decision go on waiting for each other (2027-01-01, S3683, `overlap_by_decision`)

- **Weighed**: a further attempt after S958, not enough because other: 538's five mends of one rule went one after another, and no count had been made of
  tasks that only serve. **The cause**: they work on the same code, which their files do not say; the shared decision is what tells of it.
- **Taken**: the rule stands, unchanged, and a test holds the case. 61 of 166 such pairs stopped a hand-in (37%), 185 of 8,183 with no decision
  in common (2%). The premise does not hold either: all 208 pairs wrote a page of the decision.
- **Taken**: the wait costs order, not work: a place stood empty beside such a wait for 3.0 minutes in the first 20 hours, 0.25% of the time.
  S958's case to reopen did come true in those lines, 4 of 35 (11.4%, its own line being 10%); by time it is too little to weigh against the stops.
- **Taken**: the looks of S958 and S3413 read the empty places from `why`, where no decision or file is ever named, and so always 0: they read `held` now,
  and the next look of S958 may so read a miss.
  S958's reader of tasks finds those of a feature's `tasks/closed/` too.
- **Rejected**: no wait where both files say what they touch: 12 of 25 stopped. None where they serve two different rules: 15 of 48.
- **Measurements**: `measurements/2027-01-01/s3683-serves-alone/results.md`.
- **Reopens**: places empty beside such waits for over 2% of the time (GUESS), or the share of such pairs that stop falling near the others' 2%.

## The runner tells once of each round of waits that stands (2027-01-01, S3706, `unread_wait_refused`)

- **Weighed**: a first attempt at this trouble: S2747 refuses a round where one writer closes it and left one written apart to S3706. **The
  cause**: each check at writing reads one writer's tree (`wait_rounds::introduced`), and a hold or a stopped builder's report is in no task file.
- **Taken**: the sweep that tells a wait on nothing also reads every round that stands on `staging`, the waits of `make pool-hold ON=F<n>`
  and of a report's `until <task> lands` with it (`lookup::standing_rounds`), and wakes the session once a round.
- **Rejected**: a red of the snapshot: it would hold every batch for two tasks.
- **Rejected**: lifting a wait by itself: which of the two is wrong is a judgment.
- **Measurements**: `measurements/2027-01-01/s3706-standing-rounds/results.md`.
- **Reopens**: a round that stood with no `run-round` line naming it, or one told twice while it stood.

## No program lifts a hold that waits for the GM, or puts its task first (2027-01-01, S3728, `decision_clears`)

- **Weighed**: a further attempt after S2750, not enough because a case was left: it held a stopped builder's wait for the GM, and a
  `make pool-hold` entry recorded no such wait. **The cause**: `make prioritize` lifted every hold of what it put first, whoever called,
  and on 2027-01-01 at 22:31Z, run for a figure past its limit, lifted S3694's; a builder started at 22:34Z.
- **Taken**: `ON=GM` or `GM:Q<n>` records the wait, and no program lifts such a hold or puts its task first. `make pool-hold` refuses a
  reason that tells of the wait without one. A hold the GM did not name the task over is lifted by no priority. A hold set again over
  such a one keeps the word. A filing of the runner or of an agent it started is no naming of the GM's and lifts none; `make run-stop`
  asks for the word as `make pool-hold` does.
- **Rejected**: reading the reason when a lift is asked: a wait worded another way would be lifted.
- **Measurements**: `measurements/2027-01-01/s3728-gm-holds/count.py`.
- **Reopens**: a task that waits for the GM briefed or put first by a program.

## A new form of the task files lands its reader before any file is written in it (2027-01-01, S3738, `unread_wait_refused`)

- **Weighed**: a further attempt after 494 T60, not enough because a case was left: it asks a wait clause as it is filed, by the build that files it. S3730 put quotes
  round the header values of 595 open task files in the commit that taught the reader to take them off. **The cause**: the lane's runner reads task files from `staging` and
  runs code from `develop`, so it read the new form with the old reader: S3452, which waits for 2027-01-30, was briefed within half a minute.
- **Taken**: the hand-in and `make file-staged`, which run on `develop`'s tools as the runner does, read each open task file before and after the
  move, and refuse one whose header stops reading, whose value is its old one in new marks, whose marks hide a wait or whose wait moved to a field no tool knows (`task_forms::introduced`).
- **Rejected**: a red of the correctness tier, which comes after `staging` moved: the runner had read the files by then.
- **Rejected**: `waits::unread` telling a clause before a quote: it knows one mark, and a hold with no clause (S3591's) would still be lost.
- **Measurements**: `measurements/2027-01-01/s3738-task-forms/results.md`.
- **Reopens**: a task briefed before the time its file names, or a refusal of an edit that changed no form.

## A wait that names only tasks is refused where no tool reads it (2027-01-02, S3788, `unread_wait_refused`)

- **Weighed**: a further attempt after 494 T60, not enough because a case was left: it refused a clause in no form only after the tags
  or at the title's end, so S1512, S1514 and S1515 each named the task before it mid-title and were read as waiting on nothing. **The
  cause**: a clause mid-title was taken for a quotation whatever it held.
- **Taken**: `waits::unread` also refuses a mid-title clause whose words are only task or feature ids and `lands`, unless a quote mark
  stands before it. The three tasks got `waits-on`.
- **Rejected**: reading the clause where it is written: a title that only tells of a wait would hold its task unseen.
- **Rejected**: refusing every mid-title clause: titles quote the form and tell of dates (S1299's).
- **Measurements**: `measurements/2027-01-02/s3788-misplaced-waits/results.md`.
- **Reopens**: a task started before one its title names in other words, or a quoted form refused.

## A lane repair whose builder asked for a suite's estimate waits for its lines too (2027-01-02, S3815, `too_early_held_off`)

- **Weighed**: a further attempt after S3801, not enough because a case was left: it held a run-list task, and a lane repair's
  move, named `<task> (repair r<n>)`, matched no tree in `estimate::made`, so its hold ended at once; `handout::idle::stopped`,
  which briefs a stopped repair again, read no hold. **The cause**: the hold knew its task by its name alone, and a repair has
  another name and another brief path. Read in the code, not seen to happen.
- **Taken**: `estimate::made` reads the task out of a repair's name; `policy::early::repair_estimate` is asked before a stopped
  repair is briefed again, and that wait counts as no failed try; `dispatch::run` keeps the repair's tree. A later brief of the
  repair ends the hold.
- **Rejected**: the hold read by `dispatch::run::resume`: a held-off end never reaches it; `stopped` is what briefs it.
- **Rejected**: every hold made to stop a repair's brief: a red waits for its repair, and no other wait was seen to loop.
- **Reopens**: a repair briefed again before the lines stand, or one held after they do.

## A task whose builder asked for a suite's estimate is held till the lines stand in its tree (2027-01-02, S3801, `too_early_held_off`)

- **Weighed**: a first attempt at this trouble; S3815, filed by this task's build half and landed before its closing half, did the same for a lane
  repair. **The cause**: a hold knew only times, landings and the GM's word, so a `NOT met` that waited on an act of the session's was
  briefed again at once. S3793 had three builders on 2027-01-02, each stopped at the same missing lines.
- **Taken**: a report that names `make expected-suites SUITE=<suites>` while stopped makes the hold. It ends once each suite has a line in that
  tree's `expected-suites.tsv` and the file was written after the report, since a suite with lines may be asked for again.
- **Rejected**: the runner having the estimate made: two more agents started in a builder's tree, where the hold, its wake and its resume stood.
- **Rejected**: a changed task text ending this hold, as it ends the others: it makes no suite's lines.
- **Measurements**: `measurements/2027-01-02/s3801-estimate-asks/results.md`.
- **Reopens**: a second builder ended on the same ask, or a task still held after its lines were written.
