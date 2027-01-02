## 2026-12-30: a push whose plan gate could not run: held, or passed as owing nothing (repair r785, `push_held`)

- **Weighed**: a plain bug: `plan-gate.sh` read no output as nothing owed, whatever the exit. In check-5068 the kept build it ran was removed
  under it, and the suite's push with no plan review landed.
- **Taken**: a failure that names no feature refuses the push, logged as `gate-unanswered`; the removal is mended too, in `tools_prune`.
- **Rejected**: `PLAN_REVIEW_OK` passing it: its record names what was held, and here nobody knows. Running the push again asks anew.
- **Reopens**: a `gate-unanswered` row that a second push did not clear.

## 2026-12-31: the bundles searched for a cited task told NOT FOUND (S3009, S1766's date trigger)

- **Weighed**: the search that S1766 set for 2026-12-29 (`history/09.md`).
- **Taken**: none of 2202 bundles built since S1766 landed says it, so its date trigger is taken out, as that entry says.
- **Reopens**: a bundle that search names.
- **Measurements**:
  - `measurements/results/2026-12-31T03-22-00Z/results.md` (`measurements.jsonl` line 2): no bundle of 2202 says it.

## 2026-12-30: an analysis is read by an agent that did not write it, before its hand-in (S2589, `analysis_read_by_another`)

- **Weighed**: a first attempt at this trouble: a measurement landing no code owes no plan review since 489 T89, and nobody made its figure
  again. S2583 read three blocked plan reviews of such work, and two corrected a figure (S1877, S2311). **The cause**: question 9 of the
  Measurement list has another go back to the source only where its author sees that the act is dear to undo.
- **Taken**: `analysis-read`, on Opus at low effort since it weighs a conclusion, dispatched by `make decide` and asked for by the hand-in.
  One reading: what it blocks on is mended and said so, as `harm_earns_a_round` has it for a finding with no harm.
- **Taken**: every measurement owes it unless its section says why nothing rests on the figure. Of the 12 standalone analyses S2583 counted, 6
  were filed as `two compared`, 5 as `one figure`, 1 with no list, and none as an analysis.
- **Rejected**: the sort `an analysis` as what asks for it: it would have caught none of the 12. And the brief's `KIND=measurement`: 73 of the 78
  briefed measurements that land no code were briefed `fix`. The task's own type and kind ask, and its saved record.
- **Rejected**: the plan review, which reads the section and never the source; and a second reading after a mend, at the price of the first.
- **Rejected**: the verdict kept outside git as a plan review's is: beside the record, whoever rests on the figure meets it. That a builder could
  write it is seen at the look, by the agent's own runs.
- **Reopens**: fewer than 1 of 20 readings that change what a record says (`review_kept_by_its_finds`); or `**Plain figure.**` said of a figure that a setting was
  then changed on.

## 2026-12-31: the whole-batch review and its setting: kept behind the setting, or taken out (F534.T02, `builder_tier`)

- **Weighed**: a further attempt after 464 T06, 464 T09, 464 T138, 483 T55 and 533 T12, not enough because other: they were enough at the values
  they served, and 477 T290 then moved the review to each builder, so their code stood for values nobody sets. **The cause**: the review came at
  the end of the line, when builders wrote no plan.
- **Taken**: out, with `review-tier`, its command, its agent and every reader's branch. The GM, 2026-12-30: "something we already moved to the
  builders and should simply eliminate". It last ran on 2026-12-09.
- **Rejected**: the setting kept with the one value `builder`: each reader would still carry a branch nobody runs.
- **Taken**: one line stays, `[review-tier]` in `.settings/switches.toml`: a tool built earlier would read its own default without it, and ask for
  a review whose agent is gone. F534.T05 takes it out.
- **Reopens**: a fault on `main` that lay between two changes of one batch, looked for after 534's watched batch.

## A task's section is matched by its own blocks alone, never by the plan's preamble (2026-12-31, 534 T08, `blocks_judged`)

- **Weighed**: a first attempt at this trouble. **The cause**: a section's empty text before its heading has the key `preamble`, which in the
  record is the feature plan's preamble, so its BLOCKED refused every small change of the feature (534 T07's hand-in, 2026-12-31).
- **Taken**: `section_blocks` leaves that key out, read by `section_blocked`, `section_clear`, `delta_told`, `settled_in` and `mended.rs`.
- **Rejected**: the empty block skipped in `section_blocked` alone: `make decide` would still call an owed plan preamble nobody's to dispatch.
- **Reopens**: a task refused, or a block left unsaid, over a preamble that its section holds text in.

## The plan review still sent after the work: the page's two orders, and the note at the checks (2026-12-31, S2572, `reviewed_beside_work`)

- **Weighed**: a further attempt after S2278, not enough because other: it put the brief and `common.md` right and left `fix.md` with two orders.
  The review first, says one paragraph; the next says to make a change under 100 lines first and learn its size from the checks. A builder who
  does that learns that a review is owed once the work is done: of 200 first reviews waited on from 2026-12-29 to 31, 197 were sent after
  a check had run (`measurements/2026-12-28/s2278-review-waits/results.md`).
- **Weighed**: S2278's figure `plan-review-min`. Its first look, an hour after the landing, read 2.2, mostly of builders briefed before it; the
  looks since 2026-12-29T22:24Z read 0.2 to 1.9. It falls too where more tasks are small, so the count of reviews sent after a check takes its place.
- **Rejected**: every fix sent to review first: the GM's bars let a change under 100 lines go without one (S1972).
- **Rejected**: the checks refused until the review is sent: a wait is 70 s at the median, and a refusal would hold work that is right.
- **Taken**: the builder judges the size by its approach and sends the review first where it looks larger; and `make builder-checks` and `make decide`
  tell one whose work has passed the bound to send it now.
- **Reopens**: over half of first reviews still sent after a check.

## A mended block of the plan's own is settled as a section's is (2027-01-01, 534 T15, `harm_earns_a_round`)

- **Weighed**: a first attempt at this trouble: on 534 T13 a block review whose findings named no harm was sent again after its mends. **The cause**: `reviewed` in `mended.rs` read the judged blocks from one task's section alone.
- **Taken**: a block no section holds is read from `plan.md`; a review of such blocks alone is settled by `make plan-delta` as "the plan".
- **Rejected**: settling another task's block with this one's: its mend is that task's to say.
- **Reopens**: a mended review sent again, or a finding with a harm cleared by this.

## A judged block since removed from the plan holds no mend back (2027-01-01, 534 T17, `harm_earns_a_round`)

- **Weighed**: a further attempt after 534 T15, not enough because a case was left: `reviewed` in `mended.rs` found no text for a removed block and settled nothing. **The cause**: every block of the judged row was taken to be in the plan still.
- **Taken**: a key `plan.md` no longer holds is passed over, both in the blocks read and in telling a review of the plan's own blocks alone; another task's block still stops it.
- **Rejected**: a mend asked of the removed block: it has no text to clear.
- **Reopens**: a mended review sent again, or a finding with a harm cleared by this.

## The recorder of a procedure's close-out taken out (2027-01-01, S2629)

- **Weighed**: `make procedure-close` wrote the row that stands for a procedure task's plan review. It checked a conversion's evidence alone,
  and no conversion is left.
- **Taken**: the command is gone; `reviewer_records` says that such a row is its procedure's own recorder's to write. The hold on the tick
  stands, and meets nobody while no procedure stands.
- **Rejected**: a recorder with no evidence to check, kept for a procedure not written yet.
- **Reopens**: a procedure that replaces the plan review (S3515).

## A build half's commit is read as its task's work wherever the review is let go (2027-01-01, S3546, `build_half_later`)

- **Weighed**: a further attempt after 461 T44 and S1717, not enough because nothing enforced the rule: at S3375 and S2302 `make decide` offered the
  filing checklist in a closing half, reading the tree against HEAD alone. **The cause**: the build half's code is a commit on `staging`, which no
  reading of the tree holds.
- **Taken**: `build_halves` in `checklist.rs` gives the build half's commits from the pool's log; `make decide`, the small-change count and the
  hand-in read them beside the tree, as the tick read them already.
- **Rejected**: every closing half sent to review: a build half of comments or documents alone lands no code.
- **Reopens**: a closing half let off its review over a build half's code.

## A task's details over its unfilled stub are no writing of its section (2027-01-01, S3566, `blocks_judged`)

- **Weighed**: a further attempt after 451 T462, not enough because a case was left: the round arbiter's accept marked F535.T14's unfilled
  section CLEAR. **The cause**: a task that is a file of its own holds its details, or a folded note, over the stub, and the plan's reader puts
  them under a heading of the task's, which `unwritten` took for a written block. 207 open tasks hold such words.
- **Taken**: that first block counts for nothing unless it opens an approach or says a small change. No recorder gives an unwritten section
  a verdict, and a CLEAR already recorded on a stub answers for nothing.
- **Rejected**: a command that takes a verdict back: 117 blocks of stubs held one, and each would have to be found and named.
- **Rejected**: the details known by their opening word alone: 90 of the 207 open with a folded note or another.
- **Measurements**: `measurements/2027-01-01/s3566-stub-verdicts/results.md`.
- **Reopens**: a section somebody wrote told that it is the unfilled stub.

## A review of several tasks holds a small change only where a fault names its task (2027-01-01, S3603, `small_change_unreviewed`)

- **Weighed**: a further attempt after S1836, not enough because a case was left: one review of the whole plan gives its BLOCKED to every block it
  read, whichever task its faults name. F535.T29, of no code line, was refused at its hand-in for faults of other tasks, and `make decide`
  had told F535.T27 and F535.T28 that no review was owed. **The cause**: a verdict is kept by block and its faults by review, and the line's
  reader asked the block alone; `make decide` did not ask at all.
- **Taken**: `small_blocked` in `status/blocked.rs` is asked by `make decide`, the hand-in and the tick. It reads the faults of the review that
  gave the block its verdict. A fault that names none of the tasks read holds them all, and a range (`T25 to T29`) names none.
- **Taken**: a section's own BLOCKED review holds the line too. It gives the blocks no verdict, so the line passed it.
- **Rejected**: a range read as each of its tasks: such a fault is of the plan's own tables, and it held F535.T29.
- **Rejected**: the verdict of a block written at the recording by its own faults: the records made before would hold their tasks still, and the
  review of any change that is not small rests on that verdict.
- **Measurements**: `measurements/2027-01-01/s3603-joint-reviews/results.md`.
- **Reopens**: a small change let go that landed with a fault the joint review had found in it.

## A figure is read again by its first user only where something rests on it (2027-01-01, S3622, `analysis_read_by_another`)

- **Weighed**: a further attempt after S3370, not enough because a case was left: RN-063 ends with "a measurement's figure is a claim to be re-read by its first consumer", and its mark named no rule on that.
  **The cause**: the session wrote it under a note about lint.
- **Taken**: no rule changes: what the GM or a setting will rest on is read by another before it is handed in, sooner than by its first user. Answers RN-063 with `analysis_read_by_another`.
- **Rejected**: the same of every figure by whoever quotes it: that work would be done once for each reader.
- **Reopens**: a wrong figure acted on that came from a measurement excused as a plain one.

## What the reviews find is counted by class at the look every 30 days (2027-01-01, S3650, `review_kept_by_its_finds`)

- **Weighed**: a further attempt after S2587, not enough because nothing enforced the rule: it gave the bars to whoever had counted, and named nobody to count, nor when. **The cause**: each count of
  what reviews find was made for one question and ended with it.
- **Taken**: the count at the look every 30 days, by a script, with the refusals that name a harm read and sorted. The GM asked that the process reviewer have "metrics available which perform those
  kinds of classifications", and that it "can periodically review" the audit's figures. Answers RN-048 with `review_kept_by_its_finds`. Answers RN-212 with `review_kept_by_its_finds`.
- **Taken**: nothing ends on the first count: of 493 reviews of four days, 36 in 100 refused something with a harm. Those of tasks of type Review found none in 21 runs since 2026-12-27, too few to end them.
- **Taken**: the question left open since S3426 is answered as far as the record goes: 5 of 158 tasks with a filing checklist alone brought a later fault, 71 of 766 reviewed ones. So the checklist stays.
- **Rejected**: a field for the four classes in each verdict: every review would pay for what one look in 30 days reads, and the field `harm` already tells the two kinds the bars need, near enough.
- **Measurements**: `measurements/2027-01-01/s3650-finds-by-class/results.md`.
- **Reopens**: a look that leaves the count out, or one whose reader sorts over half of the refusals with a harm as the scope alone (a GUESS).

## The two orders compared: a review before the work, or after its checks (2027-01-02, S1202, `reviewed_beside_work`)

- **Weighed**: a further attempt after 516 T28, not enough because other: it was decided on the time waited alone, and the comparison of what the two orders find was left to
  this task. **The cause**: nothing read the verdicts beside what the builder had done when it sent the review.
- **Taken**: no rule changes. Since 2026-12-28 both orders are BLOCKED alike (84% of 44, 82% of 368) and the early one saves a wait of 75 s for 0.18 of a round more.
- **Taken**: `fix.md` and `why.md` no longer say that the reviewer never reads the code. It opens it, and 13 of 24 late refusals with a harm had one that only the finished work showed.
- **Rejected**: the order turned back to after the work: the GM ruled on it, and its reopening is not met.
- **Measurements**: `measurements/2027-01-02/s1202-beside-the-work/results.md`.
- **Reopens**: faults of finished work that reach `main` and that a review sent after it would have met.
