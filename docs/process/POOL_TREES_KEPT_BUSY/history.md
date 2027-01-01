## What holds other starts back for work the GM named (2027-01-01, S3657, `designated_only`)

- **Weighed**: a first attempt at a question of RN-239: whether a tool, or only a session's attention, holds other starts back. **The cause**: the note's mark did not name this rule.
- **Taken**: no change: `make designate` holds them back where the GM wants that work alone. Answers RN-239 with `designated_only`. Why it is not done unasked: `BUILDER_SCHEDULING_POLICY`'s history.
- **Reopens**: a start of other work while a designation stands that the rule does not list.

## Tasks that wait on each other are refused, and a refused second brief is tried again (2027-01-01, S2747, `unread_wait_refused`)

- **Weighed**: a first attempt at this trouble: 532 T24 and T64 each waited for the other, and T24's tree stood with no builder from 01:55Z to 02:22Z on
  2026-12-29. **The cause**: the runner briefed a stopped task again once, as it read the end, and nothing that looks for stopped builders took one whose brief was
  refused; and each place that takes a wait asked whether the task waited on exists, never what that one waits on.
- **Taken**: the end is marked `unstarted`, and the look for stopped builders at each pick takes it like any other, held back after a refusal as they are.
- **Taken**: a wait is followed through the open tasks it names, a feature's by its open tasks, and refused where it leads back (`lookup::round`): one reading, asked at the
  filing, by `WAITS=`, at the hand-in and by `make file-staged`.
- **Rejected**: the runner telling of a round that stands, as the mend itself: it would be found after the trees stood. As a backstop, for one whose halves two writers file
  apart, it is left to S3706.
- **Rejected**: only two tasks that name each other: three in a round stand as still.
- **Measurements**: `measurements/2027-01-01/s2747-wait-rounds/results.md`.
- **Reopens**: a round of waits on `staging`, or a stopped task left in its held tree after what refused its brief was gone.

## A task a move touched is ranked in from its own file, no other's read for it (2027-01-01, S3523, `runner_dispatches`)

- **Weighed**: a further attempt after S3496, not enough because a case was left: it kept the parsed files over a move, and the ranking in of a moved task still asked its steps of every task.
  **The cause**: those steps were the whole ranking's, where one reading serves hundreds of tasks; for one to three each made a list of all 2,800 to take a word of one.
- **Taken**: a standalone task's type, box, performance heading and wait for `develop` read from its own file; the processes read only where a moved task overlaps a held tree.
- **Taken**: the features' folders listed again only where one of the two they stand in moved, and the standalone files of a commit put in order once for the repairs, the holds and the pick.
- **Rejected**: the same shortcut for the processes in a whole ranking: its hundreds may well hold an overlap, and would then be gone through twice.
- **Rejected**: the start log unread where no set-down names a moved feature: it took each for a started one, and offered the tasks of a draft never started.
- **Rejected**: the repairs and the holds here too: theirs are passes over the logs, another change, S3538.
- **Measurements**: `measurements/2027-01-01/s3523-moved-alone/results.md`: a median of 0.59 processor seconds a pick after such a move, 1.05 before.
- **Reopens**: a task briefed that a command's own ranking, over the same records, would have held back.

## The designated work's set is the kept ranking's, corrected by what moved (2027-01-01, S3497, `runner_dispatches`)

- **Weighed**: a further attempt after S3439 and S850, not enough because a case was left: both kept the set while nothing moved, and `staging` moves every minute or so.
  **The cause**: the runner made the set twice, once in each ranking and once for the trees of stopped builders, which asked every feature again at each move.
- **Taken**: once the branch moved, the set of the ranking the sweep keeps, with what moved let in or taken off as the ranking in does it (S3403). It lapses with that ranking.
- **Taken**: a move of the coordinator's `HEAD`, which ends the ranking, does not end the set: what its commits changed of the specs is taken in as a branch's is.
- **Rejected**: a set corrected by itself, beside the ranking's: it is walked whole again at its 60 s in any case, and two corrections could come apart.
- **Rejected**: an edited member's waits walked at once: what an edited member newly waits on comes in with the next whole ranking, some 30 s later, as for the picks.
- **Measurements**: `measurements/2027-01-01/s3497-designated-set/results.md`: 0.5 processor seconds of an unoptimized build where the whole walk took 6.5.
- **Reopens**: a member's stopped builder passed over as outside the designated work for more than a minute.

## The logs are sorted once and added to, not gone through at each pick (2027-01-01, S3538, `runner_dispatches`)

- **Weighed**: a further attempt after S3523, not enough because a case was left: it ranked a moved task in from its own file, and the repairs asked beside it still went through both logs.
  **The cause**: an answer kept by a log's size ends with each line added, and a hand-in adds one to both logs in the second it frees its place, so some 110,000 lines were sorted again for two.
- **Taken**: what a reader makes of a log's rows kept with how many rows it was made of, the rows added since put to it alone (`Grown`): the repairs' lines, those the runner owns, and the hand-ins.
- **Taken**: a feature's box lists kept while its own pages on `staging` stand, and what `develop` ticks while `develop` stands, for the holds that wait for a feature's task.
- **Rejected**: the open repairs themselves carried from one pick to the next: an entry closes by a later hand-in of its task, a moved branch or a tick, and each would need its own correction.
- **Rejected**: an index by the lines' event alone: 6,270 done and 8,626 owed lines would still be gone through each time.
- **Measurements**: `measurements/2027-01-01/s3538-logs-added-to/results.md`: the repairs a median of 37 processor milliseconds, 320 before; a pick with nothing to rank in 28, 344 before. The holds are not shown to be much quicker, and a pick that ranks a task in still takes some 300: S3558.
- **Reopens**: a repair offered or passed over by the runner that a command, reading the logs whole, has otherwise.

## A task waits for the tree that has changed the file it names (2027-01-01, S3413, `overlap_by_change`)

- **Weighed**: a further attempt after S958, not enough because a case was left: it reads what both tasks say, and 118 of 228 stopped hand-ins were
  of pairs that say nothing in common. **The cause**: what a task will change is mostly found out as it is built, and no handout looked at that.
- **Taken**: the files a held tree has changed by the handout count as its paths, met by a whole file or a page of the decision: 15 of the 32 pairs so
  held stopped a hand-in.
- **Rejected**: met by the package, as named paths are: 10 more stops for 209 more pairs made to wait.
- **Rejected**: two trees told of each other at a builder's check: both have done the work by then, and the merge costs the same. The check already
  asks what the hand-in would stop on (`CONFLICT_ASKED_BEFORE_COMPILE`).
- **Taken**: 86 of the 118 are left, which nothing either task said or had changed foretold, most of them passages of Rust sources. Filed as S3561.
- **Measurements**: `measurements/2027-01-01/s3413-changed-so-far/results.md`.
- **Reopens**: a place left empty because every ready task waits on a changed file, or a pair handed out beside a change of the file it names.

## A page that no move touched is not read again for a pick (2027-01-01, S3558, `runner_dispatches`)

- **Weighed**: a further attempt after S3538, not enough because a case was left: it took away the passes over the logs, and a pick that ranks a moved task in, and the holds, still read pages the move had not touched.
  **The cause**: an answer kept by a branch's tip, or for one ranking, ends at every hand-in, though that moves one file or two of some 2,800.
- **Taken**: the coordinator's own rulings kept while their files' sizes and times stand, and the crates while no top folder of code moves.
- **Taken**: a standalone task's box read from its own file for the holds, the priority, the run list and the light tasks, and a folder's files found in an ordered listing.
- **Taken**: the pool's briefs and the lane's too-early moves sorted once and added to (`Grown`), and the rulings of a revision as S3469 keeps them, which landed meanwhile.
- **Rejected**: the gathered work itself carried over a move and corrected: each of its steps would need a correction of its own, as S3496 found.
- **Rejected**: the log passes the filing folded in: they go over rows already parsed, and did not appear in the profile.
- **Measurements**: `measurements/2027-01-01/s3558-pages-kept/results.md`: a pick that ranks a task in takes 31% to 39% fewer instructions, the holds 13% to 35%, the answers the same. The programs of git it starts are left: S3579.
- **Reopens**: a task briefed or held by the runner that a command's own ranking, over the same records, would have otherwise.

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
