## A feature's size capped (2026-12-16, 489 T02)

- **Weighed**: features left to grow, their large files split or archived; or a cap on a feature's tasks until the process reviewer
  has looked (RN-199). The GM's words are in 489 request.md, "2026-12-16: close out a long-lived feature, a 100-task cap until the
  process reviewer looks".
- **Rejected**: splitting and archiving alone: the files stay in the feature's directory, where an agent may still load them.
- **Taken**: `task_cap`, at the GM's 100, with the count as 489's spec has it (FR-001). Answers RN-018 with `task_cap`.
  Answers RN-052 with `task_cap`. Answers RN-176 with `task_cap`. Answers RN-179 with `task_cap`. Answers RN-181 with `task_cap`.
- **Reopens**: the process reviewer's ruling on RN-199; or, of the last 500 landed tasks, more than 20% filed in features that filled
  while under 200 KB, or more than 5% whose filing needed a successor's claim of over 30 minutes of session time. Every figure is a
  GUESS, the 200 KB and the 30 minutes those of `docs/process/audits/feature-task-cap.md`.

## A closed feature refuses a task (2026-12-16, 489 T02, 489 D2)

- **Weighed**: a filing into a closed feature kept, with a word said of it, as 470 T153 had it; or refused.
- **Rejected**: kept with a word: the box would sit open where no live work looks.
- **Taken**: `closed_takes_none`, whatever the feature's count.
- **Reopens**: live work that reads a closed feature's directory again.

## The move of a closing feature's tasks (2026-12-16, 489 T04, 489 T05)

- **Weighed**: a moved task keeping its number, or taking its successor's next one (489 D4).
- **Rejected**: keeping it: 477's open ids ran to T644, so the successor's own ids would have jumped past them.
- **Taken**: `moved_only_at_close`, with `old_reference_followed` for the ids left behind, and `successor_part_filled` at 50, a GUESS of
  489's spec (FR-011).
- **Reopens**: an old reference that a reader does not follow, or a further close-out with a successor that reaches the cap within
  the next 200 landed tasks after the move (a GUESS).

## A full feature left open (2026-12-19, 494 T99)

- **Weighed**: a full feature closed and its open tasks moved, which 489's spec preferred until then (FR-013); or left open, its new tasks
  going to a successor. The GM's words are in 494's request (`request/03-2026-12-17-a-hook-never-compiles-the.md`), "2026-12-19: a feature
  at its task cap is left open, not closed".
- **Rejected**: closing it: the GM found that "unnecessarily complicated", and had meant the one large close-out to happen once.
- **Taken**: `full_left_open`, and `moved_only_at_close` kept for a feature he asks to close.
- **Reopens**: the GM's word.

## An ident of its own (2026-12-25, 528 T21)

- **Weighed**: which decision owns the cap, which cited a GUESS: `FEATURE_FILED_WITH_GM_APPROVAL`, `FEATURE_CLOSES_WITH_REPORT`,
  `MARKDOWN_SIZE_CAPPED`, `PLAN_READ_BY_SECTION`, or an ident of its own.
- **Rejected**: `FEATURE_FILED_WITH_GM_APPROVAL`: it asks whose approval a new feature has. Its `overflow_line` reads this cap, but
  another cap would not reopen who approves.
- **Rejected**: `FEATURE_CLOSES_WITH_REPORT`: it says what a close must carry, and a full feature is not closed.
- **Rejected**: `MARKDOWN_SIZE_CAPPED` and `PLAN_READ_BY_SECTION`: they bound one file and one read, whatever the feature's size, and the
  cap was set because the GM did not hold that to be enough.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-32-40Z/` - of the features filed since the cap, 20 hold 90 to 99 tasks and none more. Their
    directories hold 0.34 MB at the smallest, 0.68 at the median and 2.25 at the largest, so none is under the 200 KB. What claiming
    a successor costs was not timed.
- **Reopens**: a rule about how many tasks a feature holds, or where its tasks go, found in the code that this card does not hold.

## The general features' tasks made standalone (2026-12-25, 498 T12)

- **Weighed**: the open tasks of the follow-up and procedure features left in them at the move of `specs/`, or made standalone tasks, which
  498's spec asks (FR-008), the GM wanting them in a backlog of single files.
- **Rejected**: leaving them: each such feature reaches its cap and needs a successor, though nothing but the filing joins its tasks.
- **Taken**: `general_to_standalone`, its two names 498 T12's plan section's, a held task left in place by 498's
  FR-010. `moved_only_at_close` stands for a move into a successor.
- **Reopens**: a general feature filed again after the move.

## One task moved by itself (2026-12-25, S1522)

- **Weighed**: a command of its own, or the closing move given one task's name.
- **Rejected**: a command of its own: it would carry the same file, reviews, holds and queue place by a second copy of the code.
- **Taken**: `one_task_moved`, for the reason in `why.md`. `old_reference_followed` now holds for a standalone task moved into a feature
  too, which its readers had not followed.
- **Reopens**: a task that must be moved while its builder works on it.

## The last task moved away closes its feature (2026-12-25, S1537)

- **Weighed**: one task's move closing nothing, against closing the feature whose last open task it takes.
- **Rejected**: closing nothing: no tick and no hand-in follows, so a finished feature would stand open with nobody told.
- **Taken**: `one_task_moved`, the close itself being `FEATURE_CLOSES_WITH_REPORT.last_task_moved_away`.
- **Reopens**: a feature closed so that still had work to be filed in it.

## Tasks moved one by one (2026-12-26, S1872)

- **Weighed**: a group of tasks moved whole, against each task by itself.
- **Rejected**: the group: only a line of a feature's `queue.txt` made one, and no code reads that file any more.
- **Taken**: `successor_part_filled`: a successor is filled task by task, in the lane's order.
- **Reopens**: two tasks that one builder must take together, split between two features by a move.

## The standalone filing printed at the cap (2026-12-26, S21)

- **Weighed**: the refusal naming a successor alone, against printing the standalone command beside it.
- **Rejected**: the successor alone: six builders in one day could claim none, and left what they found unfiled.
- **Taken**: `standalone_named`, for a full feature and a closed one alike, since both leave a builder nothing to run.
- **Reopens**: work that belongs to a feature's goal filed as standalone tasks because the command stands ready.

## 2026-12-27: what a task costs by its feature's size (S2167)

- **Weighed**: tokens a task in features of 100 tasks or more against smaller ones, on the same days (RN-137, RN-176).
- **Taken**: `task_cap` unchanged, its ruling still the process reviewer's. No effect of size is shown: 1.06 times the tokens, 0.83 to 1.33.
  A feature handing in over five days or more costs 1.19 times a shorter one's (1.05 to 1.35), its cause not found.
  Answers RN-137 with `task_cap`.
- **Rejected**: reading the cap as proved or as needless: a third more is not ruled out, and only two features passed 100.
- **Reopens**: as RN-199's ruling; these figures are for it.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 3.

## Every filing refused is given the command (2026-12-31, F534.T06, `standalone_named`)

- **Weighed**: a first attempt: the filing by a program with nobody to run the command, which was given none. **The cause**: 534 T02 took out the one program that filed so.
- **Taken**: that exception out. The programs that file today run `make task-add` itself, and were given the command already.
- **Reopens**: a program that is misled by a command in a refusal.

## The cap on a feature's tasks is taken out (2026-12-31, S3440, `task_cap`)

- **Weighed**: a further attempt after 489 T02, 489 T05, 498 T12 and S1872, not enough because other: the cap was a precaution until someone had
  looked, and 498 T12 freed the general features alone. S2167 found no effect of size (1.06 times the tokens a task, 0.83 to 1.33) and did
  not rule one out. The cap kept, its number raised, or the cap
  taken out with what only it needed. **The cause**: a limit set as a precaution, before a task was a file of its own, outlived what it guarded against.
- **Taken**: the cap out, decided on the GM's words of 2026-12-31: "If ripping it out will save time and tokens then we can do that [...]
  What do you recommend?" With it go `full_left_open`, `successor_part_filled` and, of
  `FEATURE_FILED_WITH_GM_APPROVAL`, the overflow line, since no feature is full. A closed feature still takes no task.
- **Taken**: `one_successor_takes_all`. The move of a closing feature goes into one successor, the last open one its spec names.
- **Rejected**: a higher number alone: `make task-move` would still share tasks out at 50 a successor and claim further ones, and the
  count, the fill and the overflow approval would be kept and tested for a case that cannot come up.
- **Measurements**: `measurements/2026-12-31/s3440-no-cap/results.md`.
- **Reopens**: a tool or an agent found reading a feature's files whole, at a cost that grows with its tasks.

## What comes much later leaves its feature (2026-12-31, S3456, `late_task_split_out`, `moved_only_at_close`)

- **Weighed**: a first attempt: the entries above are about full, general or closed features. The split made when the wait is given, against
  only at the close, as the task first asked; and the close made by a tool, against one named with its command.
- **Taken**: `late_task_split_out`, and `moved_only_at_close` widened to a feature whose every open task waits for something not soon, both on the GM's words
  of 2026-12-31 (`why.md`). Until then F532 stood open at 96 of 98 tasks done.
- **Rejected**: a checklist line for whoever files: it has to be remembered, and the filing knows the day.
- **Rejected**: a close by the tool: whether what is left is what the feature was made for is judgment.
- **Rejected**: a move when a whole kind of work is put on hold: that may lift the same day. The look names the feature once nothing else is left.
- **Measurements**: `measurements/2026-12-31/s3456-late-tasks/results.md`.
- **Reopens**: tasks split out and then moved back, or features that go on standing open for one task that waits.

## The rows a moved task leaves name its new id, their review carried (2027-01-01, S3468, `one_task_moved`)

- **Weighed**: a first attempt at this trouble: S2617 carried the moved task's own verdicts, and nobody had looked at the plan it leaves. **The
  cause**: the move left the task's rows in that plan as they were, so a hand put them right, and the plan gate rightly asks a review of
  what a hand changed.
- **Taken**: the move names the new id in each row that opens with the old one, and carries the block's verdict where the review had read that
  very text. The verdict on the task's own block leaves the old record with it.
- **Rejected**: the plan gate forgiving a row taken out by hand: what the row said of its requirements would go with no reader told, and the line
  written in its place would be owed a review all the same.
- **Measurements**: `measurements/2027-01-01/s3468-plan-rows/results.md`.
- **Reopens**: a feature's filing held for a block that only a move changed.

## The map of moved tasks is gone, and each task names its old ids itself (2027-01-02, S1521, `old_reference_followed`)

- **Weighed**: a first attempt at this trouble, a second record of each move kept beside the tasks, which the GM named on 2026-12-25: `specs/task-map.tsv`
  (489 T04) had grown to 959 lines and needed a merge rule of its own, while each new file's header already named the last id.
- **Taken**: `moved-from:` in the moved task's file names every id it had, the last first, and every reader of a move reads those headers. 145
  files were given their earlier names from the map. 66 tasks ticked while a task was a line have no file, so the name on their line in the
  closed feature's list is read too. All 885 old names of tasks that are here lead where the map led.
- **Rejected**: a list made from the headers and kept beside them: a second record again.
- **Rejected**: a file written for each of the 66: it would stand beside the line that already says it.
- **Rejected**: writing the last 74 old names here: of 73 tasks whose files went with the map project (d96f2db62bb). They have no task here, as before, and read as written; their lines
  are in `git show 0e2777b6d02:specs/task-map.tsv`.
- **Measurements**: `measurements/2027-01-02/s1521-headers/names.py`.
- **Reopens**: reading the headers found to cost a command a second or more.
