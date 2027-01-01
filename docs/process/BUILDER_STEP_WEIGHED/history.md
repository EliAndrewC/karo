## 2026-12-28: three refused steps that no open task acted on (S2507)

- **Weighed**: a further attempt after S2445, not enough because other: its command places only a task the row names, and these rows named a closed one or none.
  After S2256 too, not enough because nothing enforced the rule: S2274 and S2278 changed the steps and closed with the rows unread. **The cause**: a task
  that acts on a refused step may close with the refusal standing.
- **Taken**: by `refused_taken_out_next`, unchanged: `rust format` names S2501 and `rust comments` S2502, both refused again on S2274's answers.
- **Taken**: `make wait-reply` read again on what S2278 left, a single wait just before the hand-in. Its row states a busy day, 2026-12-26, from before S2278.
- **Rejected**: a check at the tick that a refused step's task leaves no refusal standing. `steps-refused-a-day-on` tells of such a step a day later.
- **Reopens**: a task closed with a refused row naming it, told of by that figure.

## 2026-12-28: a hand-in's step is read through whatever function writes its line (S2530)

- **Weighed**: a further attempt after S1913, not enough because the rule was too loose: it found the recipe's asking functions by what they do and left the
  hand-in's as three names. After S2403 too, a plain bug: it moved the `lane-start` line into a new function, `after_end`, so the check called
  `lane-start` idle while it ran, and said nothing of `usage`, written the same way. **The cause**: names written by hand of functions that
  stand in another crate. A fourth name, or the functions found by what they are.
- **Taken**: the second, by `row_judged`, unchanged: a function of the hand-in with a parameter `step: &str` writes a step's line. The next one needs no edit here.
- **Taken**: `usage` has a row, which waits for its reader.
- **Rejected**: rows for the parts of `tick` and `keep` that are timed through a closure or a loop: the rows of `tick` and `keep` hold their lines.
- **Reopens**: a listed step called idle whose lines the day's log holds, or a step of the hand-in that only the day's telling names.

## 2026-12-28: the repair's page goes, its three rules said where a repair's builder meets them (S2534)

- **Weighed**: a further attempt after S2279, not enough because other: it gave the repair's rules a page of their own, and its row had no count of a fault. A reader
  refused it (builder-step-check-2026-12-28T162403Z). **The cause**: a rule is written in a page when the command that could say it does not.
- **Taken**: by `row_judged`, unchanged: the page is `out`. `make decide` says where a ticked task's repair writes its section, and the brief's `REPAIR` line that a
  correctness-tier repair mends small things too (468 T91, the GM 2026-12-03). The `CHECKS` line named `make crate-checks` for a coverage red already.
- **Rejected**: a count of either fault, to have the page adopted. The lines cost less than the page and reach the builder at the moment they apply.
- **Reopens**: a repair's builder that writes in an archived section, or files a small thing its red named, twice in a week.

## 2026-12-28: the page of every builder's end is taken out (S2532)

- **Weighed**: a further attempt after S2279, not enough because other: it cut the page to 6,527 bytes and left on it what the commands say as they
  refuse. Its reader refused it again: the faults its row counts are told by `make builder-done` and `make task-add` in the builder's own run. **The cause**: a
  page kept whole for the few rules in it that no command prints. The page cut once more, or no page.
- **Taken**: no page, by `row_judged`, unchanged. The report written in the hand-in's own command and the path of the notes file stand in
  `builder-report-format.md`; a task built already on `staging` in `fix.md`; the `Built here:` line, `ALSO=` and when to file with
  `DETECTION=1` in `common.md`. None of the three pages grew past its row.
- **Rejected**: its passages on where a find is filed, `ONTO_STAGING=1`, a moot repair and `Rule unchanged:` moved to another page. The commands' own replies and
  `make builder-checks` say them, or `docs/process/feature-work/part-1.md` does.
- **Reopens**: builders that take a turn more for the hand-in and after it than on 2026-12-28, or a report that names a task built inside its own and left open.

## 2026-12-28: the fix builder's page keeps only what no command and no other page says (S2535)

- **Weighed**: a further attempt after S2256 and S2279, not enough because other: the first only judged, and the second took out the repairs' passages and
  left two rules that `common.md` or the brief say too, and a form that some fixes alone need. **The cause**: a rule was written into the
  page of a builder's kind each time, whether or not a command that the builder runs anyway could say it at the time.
- **Taken**: by `row_judged`, unchanged: the page goes from 4,512 bytes to 1,757. Said once now: the unseen fault's failing test and the wait for the
  review. The line on a task built already stays, since S2532 took out the page that said it too.
- **Taken**: the form of a small change's section is printed by `make builder-checks` beside the size, which such a builder runs before the section is
  written. `make decide` prints it too.
- **Taken**: what S2023 put in the page for a small change of our process goes too: `make builder-checks` names the entry, the citation and the trigger in one line.
- **Rejected**: the form in `make decide` alone, as the reader named it. It would cost those builders a second run of it, which is dearer than the reading.
- **Rejected**: the cause's three lines left to `make decide`. Its aims ask whether the cause goes, and not for the other sites that share it.
- **Taken**: the two counts the reader missed stand in the row. 7 of 242 changes under 100 lines had a review (`measurements/2026-12-28/s2535-small-sent-to-review/`).
- **Taken**: the page says "your checks", which the brief names, and not the command (repair r756): a refused row that names one more command than
  it did asks more, and promotion refused it (check-4485). Cut so, the row asks less in everything, and its refusal stands until a reader is asked again.
- **Taken**: by `own_page_told`, changed: such a row is told of in its builder's tree. Promotion's red was the first word of it.
- **Rejected**: a refusal that falls once the answers change. A refused row could then be reworded past its reader (S2438).
- **Reopens**: over 1 in 12 of the changes under the bound sent to a review, or a reader's refusal of the row as it stands now.

## 2026-12-29: `make decide` and `make plan-delta` both stay (S2972)

- **Weighed**: the reader's note that `make plan-delta` does what `make decide` does, its row saying "bundles the changed plan sections for a review".
- **Taken**: both stay, by `reader_notes_filed`, unchanged. `decide` bundles one named task's whole section; `plan-delta` only the blocks changed or owed
  since their verdict. No run is doubled: `decide` says when `plan-delta` would add nothing (S2304).
- **Rejected**: the rows reworded. Their words already say which is which, and an answer changed asks the reader again.
- **Reopens**: builders that run both on one unchanged section.

## 2026-12-29: two asks leave the page of every builder, and its row is left as it is (S2999)

- **Weighed**: a further attempt after S2279 and S2533, not enough because nothing enforced the rule: S2771 and S2471 each added a sentence to
  `docs/instructions/builder/common.md` for something a guard says or two kinds of work want, 8,765 bytes against a row of 7,754 (`make builder-steps`, 2026-12-29).
  **The cause**: the page is where a new ask is easiest to write; a page past its row is only told to its builder (S2208), and S2471 landed past it.
- **Taken**: by `row_judged`, unchanged: the one wait a message is left to `builder-confine`, which says it as it cuts a wait; `make bash-calls` stands in
  `rust/guard/guide/04-writing-a-guard.md` and in question 2 of `question-lists/measurements.md`. 8,420 bytes, within `GROWN` of the row.
- **Rejected**: the row's `bytes` raised. Its verdict is refuse, which stands whatever the row says since (`owes_a_reader`), so a row that asks more is
  named "take the step out". S2929 mends that, and the row's new verdict is its.
- **Rejected**: the report of a builder with no green run and the landing a task waits on taken out too. Nothing else tells either.
- **Reopens**: `make builder-steps` naming the page again, or builders reading `~/.claude/projects` on more than 171 transcripts in a day.

## 2026-12-30: the red promotion's command is named by its builder's page alone, and the brief's row is the adopted one again (S3133)

- **Weighed**: a further attempt after S2279 and S2532, not enough because nothing enforced the rule where the ask was written: 533 T01 (06ba33fd527) had
  the brief name `make promotion-fix`, which its row then listed, so a row speaking for every builder asked more, with no `faults` (`check-5051.log`).
  **The cause**: an ask of one kind of builder is written in the brief's source, which `ran.rs` counts as asked of all.
- **Taken**: by `row_judged`, unchanged: the brief's three lines of a red promotion point to step 4 of `promotion-fix.md`, which names the command and
  has a row of its own, adopted. The row `brief` is byte for byte the one adopted on 2026-12-28, key `faeff53218547343`.
- **Rejected**: `faults` given to the row. The one command more is not the brief's to ask, and no count of a fault was made of it.
- **Rejected**: `ran.rs` made to leave `repair_lines.rs` out of the commands. That file also holds lines of every repair, so an ask there would pass unseen.
- **Reopens**: a red promotion's builder that runs `make builder-done` for its hand-in, or `make builder-steps` naming `brief` again.

## 2026-12-30: the hand-in's format writes the line its row names (S3134)

- **Weighed**: a further attempt after S2530, not enough because other: it reads the lines a hand-in writes, and S3103's row named a step that wrote none.
- **Taken**: by `row_judged`, unchanged: `committed.rs` times the format as a part of the tick's step, and the row is `builder-done: part format`,
  logged `builder-done:tick:format`. **The cause**: a row was added for a call that no line timed.
- **Rejected**: the row removed, as the note says: the step runs, and would stand with no row.
- **Rejected**: a step of its own through `lined`: it would take the `stage` part as its own, and `tick`'s time already holds the format.
- **Reopens**: `make builder-steps` naming the format's row as no longer running, or a `tick` line with no `tick:format` beside it.

## Another project's promotion passes the list, which it does not hold (2026-12-30, S3179, `asked_at_promotion`)

- **Weighed**: a first attempt at this trouble. **The cause**: the runner asks the list in every project, and only the tools' own tree has one.
- **Taken**: a tree with neither the tools' launcher nor a list passes and says why; its builders take the tools' steps, judged where the tools promote.
- **Rejected**: the tools' list judged again at each project's promotion: it is the same list, and a red there would hold a change that did not make it.
- **Reopens**: a project that adds steps of its own to what its builders pay.

## 2026-12-30: a refused step's removal keeps its place on the list at every write (S3186)

- **Weighed**: a first attempt at this trouble: `refused_taken_out_next` placed the removals once, as a verdict was filed, and the list's new order by number
  (`BUILDER_SCHEDULING_POLICY.rank_order`) would have moved them at the next write.
- **Taken**: they are a slot of that order, behind the GM's own names and by their minutes a day, read from `staging`'s rows at each write.
- **Rejected**: by their number like the rest: a removal says no saving in its title and would stand behind every measurement.
- **Reopens**: a refused step still run a day after its verdict with its removal behind work that is not the GM's own.

## A refused row whose answers changed goes to a reader once more (2026-12-31, S2929, `row_judged`)

- **Weighed**: a further attempt after S2438, not enough because a plain bug: it starts a reader only on a row that `owes_a_reader`, which left out every
  refused one. S2533 and S2535 made the cuts asked of `common.md` and `fix.md`, and both stood refused with nobody asked. **The cause**: a refusal
  was kept on the row and not on the answers it was given on, though the row held their key.
- **Taken**: by `row_judged`, reworded: such a row goes to a reader by its new key, on `staging` ahead of `develop` or level with it. The refusal
  stands and is counted until a reader adopts the row, so no rewording alone clears it, which was S2535's reason against one that falls.
- **Taken**: both rows count a fault, which the program asks before any reader (`worth_weighed`): lint in a builder's tree, and a plan reviewed after the work.
- **Taken**: what S2670 asks, with it: `builder-report-format.md` is deleted and its row is `out`.
- **Rejected**: a new reading only for a row that asks less. `common.md` grew by rules that others landed (S2999), and would stay refused for good.
- **Measurements**: `measurements/2026-12-31/s2929-lint-in-a-builder/results.md`.
- **Reopens**: a refused row reworded over and over until a reader adopts it, or either page refused again.

## A builders' step is filed under a title that reaches its task whole (2026-12-30, S3214, `row_judged`)

- **Weighed**: a first attempt at this trouble. **The cause**: the titles of `step()` in `snapshot/ruled.rs` wrapped a step's name in so many words
  that `titled` cut them, so a task's title lost what it asked. S3214 named this as the cause of a refused filing; the guard log of
  2026-12-31T04:37:49Z shows the refusal was `quick-red`, which is S2294's.
- **Taken**: shorter words round the name, and the name without its colon.
- **Rejected**: the title left to `titled`: it keeps the filing in form by cutting what the task asks.
- **Reopens**: a filed task of a builders' step whose title ends in `...`.

## The fix builder's page names no command for a reading under load (2026-12-30, S3213, `row_judged`)

- **Weighed**: a further attempt after S2535 and S3133, not enough because other: S3178 added `make under-load` to the page after it, and its row lacks the command.
  **The cause**: a sentence for the few fixes of a load fault was written on the page every fix builder reads.
- **Taken**: the parenthesis naming the command is cut from `docs/instructions/builder/fix.md`. The rule `load_kept_until_mended` stands in full: a
  reading under that load, never at rest. The command is told by its own `##` line in `scripts/make/rust.mk` and `docs/generated/make-targets.html`.
- **Rejected**: `under-load` added to the row's commands: a command more asked of every fix builder for a fault few of them mend, with no count of one.
- **Reopens**: a fix of a test that load broke, called done with no reading under load by a builder who did not find the command.

## The builder's run of a changed guard's suite is taken out with its code, its reader having refused it (2026-12-31, S3368, `row_judged`)

- **Weighed**: a first attempt at this trouble with this step. **The cause**: the run did what the removed `make guard-messages` did, so its
  reader answered `NEW: NO` (`builder-step-check-2026-12-31T191207Z`), and it was already on every builder's path.
- **Taken**: the step, its verb and its list go; its row is `out`. 535 T07's plan D4 had the session ask the GM where a reader refused it: asked
  through this task's report, and one revert brings the step back.
- **Rejected**: the row reworded to speak of slow suites alone: the step would run the same suites, for the reader to judge the same.
- **Rejected**: the call alone removed, the verb kept: code that nothing runs.
- **Reopens**: the GM's word that a builder runs a changed suite, or a slow suite landing that costs more than the run would have.

## Ten steps of the log get a row, or go to the row they belong to (2026-12-31, S3422, `day_told`)

- **Weighed**: a further attempt after S3134 and S2417, not enough because a case was left: each gave a row to the lines it met, and lines written since had none.
  **The cause**: a part's line is added to the log with no name in any row, and only the day's telling finds it.
- **Taken**: by `day_told`, unchanged: eight names stand in the rows of their steps, two of them on the coverage row that is out. `found:make` and `ready:kept` lie outside the
  steps they are named for, so their minutes are added. The format program's own line lies inside the hand-in's part, and is no step.
- **Taken**: `make lint-fix` has a row of its own, for its reader to judge.
- **Rejected**: `make lint-fix` named under `make crate-checks`, which runs it first: 477 minutes over that row's 2 runs would be told of each day.
- **Rejected**: a reading: it measures nothing.
- **Measurements**: `measurements/2026-12-31/s3422-steps-without-a-row/results.md`.
- **Reopens**: the day's telling naming one of the ten again.

## The builder's run of a changed guard's suite comes back (2026-12-31, S3407, `row_judged`, `taken_out_stays_out`)

- **Weighed**: a further attempt after S3368, not enough because other: its reader refused the step as one taken out before, which only the GM's words may bring back.
- **Taken**: the GM gave them; the row holds them, dated. The cost they were told: 24.7 waited minutes a day over 13 runs.
- **Reopens**: the GM's word, or 535 T08's weighing.

## A row that holds the GM's dated words is weighed against nothing, and owes only the task that makes it cheaper (2027-01-01, 535 T41, `worth_weighed`)

- **Weighed**: a first attempt at this trouble: `make rule-history` and `plan-section` show no entry on a ruled step filed for its cost; S2582 and
  S2625 are readers disagreeing. **The cause**: `returned` was read only for a row that is `out` or brought back, never by the weighing.
- **Taken**: `worth::ruled` (the GM's words, dated, in `returned`) exempts the row from `worth::refusal` and from its reader, in the promotion,
  the builder's note and the runner's list of unread rows. Where its figures do not pay, `uncheapened` files a task unless `task` is open.
- **Rejected**: a field of its own for the ruling: `returned` holds his words already. Exempting the figures but not the reader: its refusal
  files the same removal. Exempting `until`: that is the end of the need, which no cost settles.
- **Measurements**: `measurements/2027-01-01/535-t41-ruled/results.md`.
- **Reopens**: a removal filed for a ruled step's cost, or a row that holds words of the GM's which did not rule that the step stays.

## The day's telling names a make command that many builders call and no row names (2027-01-01, S2467, `day_told`)

- **Weighed**: a further attempt after S2296, not enough because a case was left: it had the look's walk of one task ask for such a command, and 537 T06 took the
  walk out. **The cause**: the day's count was given the rows' own commands, and dropped every other before anyone saw it.
- **Taken**: a command called `CALLS` times by `CALLERS` builders in the day is told of with its calls and time, and printed by `make builder-steps-cost`. By calls and
  not by minutes, since a call that names two silent commands gives its time to the first.
- **Taken**: a row that is `out` keeps its `logged` names: four had lost theirs, and the telling of 2026-12-28 named three of them as steps with no row.
- **Rejected**: a bar on calls alone: it names the command a few tasks are changing (`make ttt`, 96 calls by 22 builders on 2026-12-30).
- **Rejected**: every page searched for the commands it names: most are for few, and only the calls say which are not.
- **Reopens**: a command that costs builders over an hour a day and that the telling did not name.
