## A task is held apart by its decision and by the paths its words name (2026-12-31, S958, `overlap_by_decision`, `paths_written_at_filing`)

- **Weighed**: a further attempt after 470 T27 and S3263, not enough because both judge the paths a task's file says it touches, and 725 of 898
  files said none. **The cause**: nobody is asked for `touches`, and a file without it was read as touching nothing.
- **Taken**: the decision a `rule` names is a path of its task, read at the handout, so tasks already open have it. At the filing, the paths of
  the title and description are written as `touches` where nobody gave any, for the filer to mend.
- **Rejected**: the rule only where a task changes it: 15 of the 95 stops. Two that serve one decision write the same files.
- **Rejected**: paths from the details too: they hold evidence and figures more than places to edit.
- **Rejected**: the brief's list of files to edit (S2552, 13% right) as the source: it was a guess from the log, for another use.
- **Measurements**: `measurements/2026-12-31/s958-held-apart/results.md`.
- **Reopens**: a place left empty because every ready task shares a decision with one at work, or the share of pairs on one decision not falling.

## A project just added has its first task worked with no step by hand (2026-12-31, S3351, `runner_dispatches`)

- **Weighed**: a first attempt at this trouble. **The cause**: the coordinator's tree, the pool, the lane's tree and the agent files were made once
  for karo, by its own move (feature 463), and nothing made them for another project. An empty pool was read as a clone with no pool.
- **Taken**: `make project-add` makes them and writes the pool's rows last, so a run cut short is gone on with by the next. A pool whose registry
  names a coordinator has room for its first tree. A builder whose project has no agent file for it is told as that and not started again.
- **Rejected**: the first builder's tree made by the command: the pool makes it at the take, as every other.
- **Rejected**: one link to the whole folder of agents: a project has agents of its own beside them.
- **Measurements**: `measurements/2026-12-31/s3351-first-task/results.md`.
- **Reopens**: a project added whose first task waits for a step by hand, or a builder started with no agent file.

## A hold is ended by a reading made after it was written, and a move carries it over both names (2026-12-31, S3417, `decision_clears`)

- **Weighed**: a further attempt after S2942, not enough because of a plain bug, in the ranking's sweep of ended holds, a lift S2942 logged and did
  not change. 538 T10's hold on `session` was lifted as ended at 23:33:20Z on 2026-12-31, in the midst of 13 moves. **The cause**: a ranking keeps
  the holds that stand from its start, read the hold's file again at its sweep, and took a hold written between the two for one past its end.
- **Taken**: a hold the kept reading lacks is judged by a new one before it is ended, so any hold set while a ranking runs stands. A moved task's
  hold covers its old id too, since `staging` shows that one open until the move is filed; the move carries the holds first or is refused, gives a
  task its whole feature's hold as it leaves, and reads each back. The log says what ended each hold.
- **Rejected**: the lists' lock held for a whole ranking: every writer would wait for it, and a ranking runs at each handout.
- **Rejected**: the read back of `make task-move` alone: the sweep may come after it, and a hold set by hand is lost the same way.
- **Measurements**: `measurements/2026-12-31/s3417-holds-ended/results.md`.
- **Reopens**: a `hold-lifted` line whose `ends` has `session` or a time still ahead, or a held task handed out under an id it had before.

## What a hand-in files or edits is ranked into the kept ranking (2026-12-31, S3403, `runner_dispatches`)

- **Weighed**: a further attempt after S3377, not enough because a case was left: 102 of 251 hand-ins also filed or edited a task, and each made the
  freed place wait for a whole ranking. **The cause**: the kept ranking could lose a task and never take one in. Any spec change but a close ended it,
  and a filing also writes `pool-designated.json` and `pool-priority.json`, each of which ended it by itself.
- **Taken**: the moved tasks alone are gathered, merged with the kept work and all of it ordered again by the whole ranking's own last steps; the
  thread beside makes a whole one meanwhile. What may change any task's place (a hold, `make designate`, a new repair) still ends the ranking.
- **Taken**: a task a moved one holds back, or that waits on it by name, is ranked in though it did not move; else a place could be given a task whose
  prerequisite was filed a moment before (found by the plan review).
- **Rejected**: the designated set and the class walks made anew for the moved tasks: 6.1 and 2.0 of 13.9 processor seconds.
- **Rejected**: the old ranking served until the next, as S3377 found: a pick must see what was filed a moment before.
- **Measurements**: `measurements/2026-12-31/s3403-ranked-in/results.md`. Places freed by such hand-ins stood empty no longer than the others, so
  the ranking is a small part of that wait.
- **Reopens**: a task briefed from a corrected ranking that a whole one would not have offered.

## A start under way has its place by its name, whatever its tree reads as (2026-12-31, 538 T20, `runner_dispatches`)

- **Weighed**: a first attempt at this trouble, beside S1550, whose `Reopens` names a builder started past the count. **The cause**: a stopped
  task's tree is held before its start, so the sweep's next pick runs beside that start. The pick reads the trees held idle, the processes
  and the lane's log one after another, and a builder that came in between was idle by the first and at work by the last: counted by neither.
- **Taken**: the sweep hands each pick its starts under way, and both counts, a new task's and the next stopped one's, take their places by name.
- **Rejected**: the next pick kept waiting for a stopped task's start: a brief takes half a minute, and the other free places would stand empty.
- **Rejected**: the three readings put in another order: one process can still come between any two of them.
- **Rejected**: every name held back counted: a builder that ended unread is among them, and its place is open.
- **Measurements**: `measurements/2026-12-31/f538-t20-start-beside/results.md`.
- **Reopens**: a start refused for a live builder in its tree, or a builder past the count beside a stopped task's start.

## What a pick reads beside the kept ranking is kept too, each part by the files and branches it is read from (2027-01-01, S3439, `runner_dispatches`)

- **Weighed**: a further attempt after S3377 and S3403, not enough because a case was left: each kept the ranking, and what a pick reads beside it
  was made again at every pick. **The cause**: a memo lasts one ranking, and the next pick is another; the launches, the two logs, the holds and the
  runner's own repairs were each read whole again.
- **Taken**: each such answer kept in the lane's runner alone, as S850 keeps the open repairs: its print the sizes and times of its files and the tips of
  its branches, 60 s at most. It is made with the asker's own memo set aside, which may be older than the print.
- **Taken**: two times read in microseconds as seconds, which ended the kept ranking's look at trees left outside the designated work never.
- **Rejected**: the specs' parsed files kept from one reading to the next: some 18 MB twice over in a process that lives days, for about 0.3 s.
- **Rejected**: prints of the log lines that matter alone: the lane's log grows by some two lines a minute, so its size and times do.
- **Measurements**: `measurements/2027-01-01/s3439-pick-kept/results.md`. The first pick after `staging` moves still makes most of it again: S3496, S3497.
- **Reopens**: a task briefed that a command's own ranking, over the same records, would have held back.

## What the runner read of a branch is carried over the branch's move (2027-01-01, S3496, `runner_dispatches`)

- **Weighed**: a further attempt after S3439, not enough because a case was left: it kept each answer while nothing moved, and a hand-in moves `staging` in the second it frees the place.
  **The cause**: an answer kept by a commit ended with that commit, so all of some 2,800 task files were parsed again for the one or two that moved.
- **Taken**: a standalone task's file, once parsed, kept by its object's id in place of its raw text; the commits asked of a branch kept over its move, by the list of those it gained.
- **Taken**: a reader that wants one task, or the open boxes alone, reads that, no longer the whole list or plan.
- **Taken**: the standalone tasks' old performance headings read from `staging`, as their boxes are, no longer from the coordinator's tree.
- **Rejected**: each kept answer corrected by the list of moved files: some eight corrections that could each go wrong, where the kept files serve them all.
- **Rejected**: the parts made ahead by `sweep::warm`: the move and the free place come in one second.
- **Measurements**: `measurements/2027-01-01/s3496-moved-branch/results.md`. The pick after such a move still takes some 0.9 of 1.4 processor seconds: S3523.
- **Reopens**: a task briefed that a command's own ranking, over the same records, would have held back; or every hold lifted at once.

## A builder is closed by its own task's line in the pool's log, not by its tree's (2027-01-01, S2328, `runner_dispatches`)

- **Weighed**: a further attempt after S2848 and S2566, not enough because of a plain bug and a case left: `closed` took any `done` in the tree since
  the dispatch line's stamp, which comes before the brief takes the tree; and `nothing is handed in` read as a hand-in. **The cause**: a builder's
  end is matched to its evidence by tree and by words, not by task.
- **Taken**: a pool line counts only where its `detail` names the task, for `done`, `withdrawn` and `light-back` alike; the denial is looked for past `is`, `commit` and the like.
- **Rejected**: the dispatch line stamped after the brief: the stamp is also where a builder's report and handoffs are counted from.
- **Rejected**: a word of its own for a stop at the context cap: its STATE never said `handed in`.
- **Measurements**: `measurements/2027-01-01/s2328-false-hand-in/results.md`.
- **Reopens**: a builder logged as handed in whose task has no hand-in.

## A task offered and not picked is told apart from one whose start was refused (2027-01-01, S3511, `empty_place_logged`)

- **Weighed**: a further attempt after S3347 and S2725, not enough because of a plain bug: S3347 counted every offered task as one whose start had
  failed, and S2725 read the trees before the pick but the builder count after it. **The cause**: that a task is offered says nothing of a start,
  and the lane's log of 2027-01-01 shows none that failed beside either count (48 at 02:51:48Z, 54 at 05:21:45Z). The first place came of the count
  raised from 5 to 6 at 02:51:57Z, the second of a builder that ended at 05:21:42Z and was read as ended at 05:21:47Z.
- **Taken**: `refused` is a task that the last pick held back, `offered` any other that is ready. `make ttt` tells these two first, since with one of them there
  no overlap left the place empty. A line of before reads its `refused` as offered.
- **Taken**: the count is read before the pick, as the trees are; a refusal that every handout meets is given as the reason.
- **Rejected**: the builders at work counted before each pick too: it reads every process and both logs, and would hold back every start.
- **Reopens**: `offered` above 0 on the line of a place that stays empty past five minutes (a GUESS): then the pick passes over a task that the ranking offers.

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
