## What `make builder-next` says of a box left open under a hand-in on `staging` alone (2026-12-26, S1672)

- **Weighed**: a further attempt after 477 T203, not enough because a plain bug: 486 T05 moved the tick into the hand-in and left
  this line, "its box ticked when it reaches develop", as it was. The line as it stood, against one that says what is still owed.
- **Rejected**: the line dropped, the task passed over in silence: a reader would not learn why it is not offered.
- **Taken**: the box is said to be left open and owed `make tick` once `develop` holds it, since the queue reads boxes from
  `staging`'s copy, where a task its hand-in ticked is not listed at all. It serves `promotion_ticks_nothing`,
  whose words are unchanged; the comments that said a promotion ticks were mended with it.
- **Reopens**: a tool's line or a comment found saying that a promotion ticks a box.

## A bare standalone id in `ALSO=`: the longer form taught, or the id read for what it is (2026-12-26, S1765)

- **Weighed**: telling every builder to write `standalone:S<n>` in `ALSO=`, against reading a bare `S<n>` so.
- **Rejected**: the telling: a builder forgets it, and is then refused for a missing plan section of a feature that cannot hold the
  task, as 503 T72 was with S1383 (2026-12-25). No feature has an `S` id, so the bare form is never in doubt.
- **Taken**: the reading, for a hand-in's ticks and for the lane's list of tasks owed one; the rule's words are unchanged.
- **Reopens**: a hand-in refused because the id of a task built inside it was read under the wrong feature.

## A task whose repair waits on `staging`: offered again, or passed over until `develop` holds it (2026-12-27, S1892)

- **Weighed**: a further attempt after 477 T261, not enough because a plain bug: the ranking reads a task's last hand-in, and an
  integrate repair's commit is none, so an ejected build half was offered as its closing half while its repair waited (529 T01, 529 T03,
  2026-12-26). Passing over a closing half alone, against any task so repaired.
- **Rejected**: the closing half alone: the tick of any task so repaired is refused until `develop` holds the repair.
- **Rejected**: a repair that no branch holds, or that is not built, read as a wait too: its task could wait for good.
- **Taken**: the ranking passes the task over while `staging` alone holds the repair, and says so. It serves `done_on_develop`, whose words
  are unchanged.
- **Reopens**: a builder briefed for a task whose repair stands on `staging` alone, or a task still passed over for a repair that `develop`
  holds; once.

## The account of a hand-in's tasks: asked of every message that filed something, of measurements, or of none (2026-12-28, S2276)

- **Weighed**: a further attempt after 464 T69, 477 T217 and 500 T47, not enough because other: the ask was too wide, and 500 T47 freed one kind of task. Of 68
  refusals since 2026-12-18, 53 were answered by a bare `Completes:` line, 2 by `Leaves open:` and 13 by neither (S2256).
- **Rejected**: measurements alone, as 464 T69 had it. Question 10 of their list has asked it at the hand-in since S1104 (2026-12-26), naming
  461 T83 and T148.
- **Weighed**: what 477 T217 rejected, a fix ticked with its rest filed (484 T05). It is let go, 2 of the 68: such a rest is an open task and is built, so
  a box is ticked early and no work is lost. A fix's section says what it leaves, to its reviewer; a small change has none.
- **Rejected**: nothing asked at all. A mistyped rest reads as one closed since, and its task would be owed a tick.
- **Taken**: no line demanded, and the hand-in's tick refuses a `Leaves open:` line whose rest is no open task, in `hand_in_accounts_for_tasks`.
- **Reopens**: more than 4 tasks in two weeks ticked by their hand-in with their own rest filed and open.

## 2026-12-28: a brief asked by hand for a tick is refused (S945)

- **Weighed**: a further attempt after 477 T539, not enough because nothing enforced the rule at the brief, the ranking's offer alone moved: `make builder-brief` still gave a pool
  tree to a task that only ticks others, where `make tick` is refused. Of 4,985 tasks briefed from 2026-11-27 to 2026-12-28, two read as ticks: 486 T13
  truly, before 477 T539, and 461 T241 misread.
- **Rejected**: no escape. The reading is by words (`owed ticks` anywhere in the line), so a task that mends how ticks are counted reads as one.
- **Taken**: the brief refuses it before a tree is taken and prints the `make tick`; `SIZING_OK` passes a misread line.
- **Reopens**: two `SIZING_OK` briefs of misread lines in a month: the reading is then too wide.

## A task built inside a hand-in while another tree's builder works on it: ticked and told, or refused (2026-12-28, S962)

- **Weighed**: a further attempt after S151, not enough because other: it refuses the line in a plan section at `make decide`, and
  `ALSO=` is read at the hand-in alone. 485 T94 named 485 T92 so, and T92's builder went on in b3 for 13 minutes, its
  whole task built twice.
- **Rejected**: the tick made and a notice printed: the box is then ticked under a builder at work, and nothing holds the notice to be read.
- **Rejected**: the runner ending the other builder by itself: its work may be the better or the further on, which the session judges.
- **Taken**: `held_elsewhere_refused`. The work is handed in without the other task, whose line wakes the session to settle the two.
- **Reopens**: a hand-in refused for a tree whose builder is gone, or a task built twice after its line stood in a report.

## A wait outside a feature is read on `develop`, whatever commit the coordinator's tree stands at (2026-12-31, S3353, `waits_read_develop`)

- **Weighed**: a further attempt after 486 T04, not enough because a case was left: it moved the queue file's `waits=` alone, and a
  task file's own `waits-on` read the coordinator's tree. In the sample project S2 stood as waiting on S1 after `develop` held S1
  closed, until the tree was moved by hand. **The cause**: a session's own work moves that tree, and no session worked there.
- **Taken**: `develop` for such a wait, or `staging` where it holds the done commit too, as 477 T61 took it; and `staging` for which tasks and features are open, as the boxes were read already.
- **Rejected**: the runner moving the tree: a session may have work in it, and a read would still be of whatever commit it stood at.
- **Rejected**: `staging` for the wait, for 486 T04's reason.
- **Reopens**: a task passed over for one that `develop` holds closed, or handed out on a wait that `develop` does not hold met.

## The pick reads settings, rulings and moved tasks as the project now has them, whatever commit the coordinator's tree stands at (2027-01-01, S3359, `waits_read_develop`)

- **Weighed**: a further attempt after S3353, not enough because left by plan (a step of a job cut into steps): it moved the reads of tasks and features, and named 15 others that still opened the tree's files. **The cause**: the tree
  is moved by a session's own work alone, and a text changed there may be on no branch yet, so neither place alone is the newest.
- **Taken**: the tree's own text where the tree changed it, and `staging`'s where the tree holds one that `staging` has replaced (`karo_os::newest`); rulings from both, since they are only added to; plan headings and the code's folders
  from `staging`, where the boxes they go with are read.
- **Rejected**: `staging` always: a setting or ruling just written would not hold until it is filed.
- **Rejected**: `staging`'s map of moved tasks for every reader of it: a builder's command, whose tree lacks the move, would be led to a task the tree does not hold.
- **Rejected**: the switches read so by the pick alone: the guards that refuse read the tree's record, and the two would disagree (S3542).
- **Reopens**: a pick that goes against a setting or ruling `staging` has held for 10 minutes, or against one written in the tree and not yet filed.

## A switch is read as the project now has it, each entry by itself, by every reader (2027-01-01, S3542, `waits_read_develop`)

- **Weighed**: a further attempt after S3359, not enough because left by plan (a step of a job cut into steps): it moved the pick's other
  settings and left the switches, which the guards read too. **The cause**: the one reader, `knobs::record`, opened the file of the
  coordinator's tree, which nobody moves where no session works.
- **Taken**: an entry that `staging` held since the tree's commit and has replaced is read as `staging`'s, in `knobs::record` itself, so that
  every reader has one value; the list of the settings (`knobs.json`) likewise, since a value set on `staging` may be one that its row alone takes.
  The answer is kept on disk for the two commits and the tree's own text, so git is asked once a move of `staging`, by whichever process
  reads first.
- **Taken**: a default set in a tree left behind is written out as an entry: taken out, it would read as the one `staging` has replaced.
- **Rejected**: the file whole, as `karo_os::newest` reads the other settings: one switch set in a tree left behind makes a text `staging` never
  held, and every other switch in it would stay at the tree's age.
- **Rejected**: the runner moving the tree, for S3353's reason.
- **Reopens**: a switch read at another value than `staging` has held for 10 minutes, the tree holding no change of its own to it; or a hook
  seen to ask git for a switch at each call.

## Whether a tooling fix is being worked, and the tasks it concerns, is read by the pick on `staging` (2027-01-01, S3555, `waits_read_develop`)

- **Weighed**: a further attempt after S3359, not enough because a case was left: its search named this reading and filed it. **The cause**: `karo_lane::fix_task` took a tree to read, which is right for
  the tick in a builder's own tree, and the pick gave it the coordinator's, which a project no session works in leaves behind.
- **Taken**: the caller says where to read (`lookup::At`): the tick its tree, the pick `staging`, with the project's newest map of moved tasks beside it, as the pick reads its other tasks.
- **Rejected**: `staging` for the tick too: a hand-in's tick is judged on the tree it is applied in.
- **Rejected**: a second reading in the queue: the two would come to disagree, and the pick would offer work whose tick is refused.
- **Reopens**: work held back for a tooling fix that a builder holds on `staging`, or handed out and refused at its tick for one.

## A tick is told from a withdrawal by the form `make task-withdraw` writes, never by the word in the line (2027-01-01, S3747, `done_on_develop`)

- **Weighed**: a first attempt at this trouble: S3119 found 3 of the 405 tasks closed on 2027-01-01 with no tick read, F535.T14 and S2272 among them, each finished and each saying `Withdrawn` in its own title or
  description. **The cause**: three readers of ticks looked for the word anywhere in the line, though `withdrawn_box` held the one rule of the form.
- **Taken**: `withdrawn_box` in all three (`ticked.rs` of `measure_where`, `landed.rs` of `process_checks`, `fixes.rs` of `measure`). The fourth reader, `mends.rs` of `pace`, reads the header: the `withdrawn` field, which it
  did not ask for, so that it judged withdrawn speed tasks
  as finished ones, or the older `verify: DONE. Withdrawn`. The tasks done on `develop` on 2027-01-01, by `make task-time-turns-and-tokens`: 409 before, 412 after, the three among them.
- **Rejected**: the undated `Withdrawn: <why>` of lines written by hand in November 2026 read as a withdrawal too: only a report of those weeks would count them, and a title may say just that.
- **Reopens**: a finished task in no report of tasks done for what its own text says, or a withdrawn one counted as done.
