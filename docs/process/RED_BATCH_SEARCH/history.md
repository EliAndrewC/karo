## A red that names no change (2026-12-20, 499 T34)

- **Weighed**: splitting the batch as for any red, or one repair on the whole candidate.
- **Rejected**: splitting: lane-628's red was cargo failing to load the workspace over a file left in a directory with no manifest. It was
  split and run whole again for two hours, and the GM asked for a change of structure (499's `request.md`, 2026-12-20).
- **Taken**: `unnamed_red_not_split`, for the snapshot batch.
- **Reopens**: a red in no unit that one change of the batch had caused.

## Where a batch may be cut (2026-12-20, 499 T35)

- **Weighed**: a cut at any commit; none inside the chain of any change; none inside a repair's chain.
- **Rejected**: any commit: lane-628's first half ended between a repair and the commit that mended it, and spec-lint refused a state no
  change had handed in.
- **Rejected**: every change's chain: over a large batch it left no part but the whole; on lane-628's candidate 236 links covered every cut
  but the whole (499 T35's plan section, measured 2026-12-20).
- **Taken**: `cut_at_chain_ends`.
- **Reopens**: a part refused for a fault of its cut, as between a mender and the commit that mends it.

## Which change of a chain is charged (2026-12-21, 499 T43)

- **Weighed**: the chain's last change, the repair, or a run at each change of the chain.
- **Rejected**: the last: over lane-628's chain it would have ejected 495 T85 for a red the repair r663 laid.
- **Rejected**: a run at each: it runs the states `cut_at_chain_ends` forbids (499 T43's plan section; its task line left both open).
- **Taken**: `chain_red_read_on_repair`, for validation's search alone, as the same plan section settles.
- **Reopens**: a repair ejected so whose red the next search found on another change.

## A suite broken outside its hook (2026-12-21, 499 T04)

- **Weighed**: charging the change the record names, or running the suite by name before it.
- **Rejected**: the record alone: check-3378 ejected 496 T20 for touching a script whose suite a stale list had broken, a list 495 T77's
  close-out wrote.
- **Taken**: `red_suite_run_on_prefix`, for promotion alone, as 499 T04's plan section settles. It has been idle since 2026-12-21, when
  `check-tier-checks` was set to `rust-changed` alone, "hooks reds environmental, held until 501 T01 lands" (commit `5e4e6f5309`).
  501 T01 is ticked; 528 T96 is filed to put the target back.
- **Reopens**: a change ejected for a suite that was red before it.

## The carried batch too (2026-12-21, 499 T48)

- **Weighed**: the snapshot batch's end, one repair of `develop` with nothing ejected, or every change ejected into one repair a feature.
- **Rejected**: the snapshot's end: no repair of `develop` answers a carried batch, so its changes left in would form the next batch, red
  again. 499 T48's task line asked for the snapshot's one-repair end; its plan section departs from it for this reason.
- **Taken**: `unnamed_red_not_split` for a carried batch, inside a split as well.
- **Reopens**: a batch carried to `main` split over a red in no unit.

## An ident of its own (2026-12-25, 528 T37)

- **Weighed**: `FOREIGN_RED_EJECTS_NOTHING`, `EJECTED_COMMITS_ONE_REPAIR`, `HOOK_SUITES_RUN_BY_CHANGE`, or an ident of its own.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it begins where the content at fault is no change's. These rule a red whose cause is not known
  yet, and the search could be cut otherwise with that decision standing.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it rules the repair of a change once ejected, and these which change that is.
- **Rejected**: `HOOK_SUITES_RUN_BY_CHANGE`: it says which suites a change owes. `red_suite_run_on_prefix` adds to them only so that the search
  charges the right change.
- **Taken**: this ident, its rules as the code has them; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-17-10Z/` - before the rules, 85 of 1,020 validation runs were red in no unit, 10 of them lane-628's; since,
    1 of 32, which ended its batch with one repair. No promotion run named a suite and no change was spared.
- **Reopens**: a change ejected by a search and found not to be the cause.

## A line taken out that opens with dashes (2026-12-26, standalone S1205)

- **Weighed**: a further attempt after S129, not enough because a plain bug. S129 gave every reader of a diff one parser that goes by each
  hunk's own line counts, and missed the one that finds the commits of a repair's chain. That one took a removed line opening `-- ` for the next
  file's name and lost the file's later hunks, so a commit that rewrote the repair's lines could be left out of its chain.
- **Taken**: S129's parser there too, for `cut_at_chain_ends`; the rule's words stand. Read in the code and shown by a test, not seen in a batch.
- **Reopens**: a commit that rewrote a repair's line found outside its chain.

## A red already met in the search (2026-12-27, standalone S2081)

- **Weighed**: a further attempt after 499 T36 and S2032, not enough because the rule was too loose: the one (`EXPENSIVE_RUN_NOT_REPEATED`) holds a
  batch of validation's whose content has not moved, the other (`RED_CHARGED_TO_ITS_CAUSE`) holds snapshots while a red stands on the tip, and neither
  reaches the parts of a search. The cause: each attempt knows a red by the whole of what was run, a batch or a snapshot,
  and not by the inputs of the crates that failed, so the
  same red under any other whole is run for again.
- **Weighed**: 477 T500 (`LANE_CARRIED_PAST_A_STICK`) turned down running one red cut of validation's again, under the same cause.
- **Weighed**: commit `fa15c41618` had the search take the answer of the very same tree, and left aside one that differs only where the red does not look.
- **Weighed**: a red kept by the Rust checks beside their greens, for every run; or the search alone taking it.
- **Rejected**: kept for every run: `CHECK_OUTLIVES_ITS_CALL` turned a kept red down, since it could outlive its mending, and
  `RED_CHARGED_TO_ITS_CAUSE.asked_afresh` wants the machine asked again. In one search nothing is mended between two parts.
- **Rejected**: the linking alone spared: 15 programs, 2.9 minutes, where the runs around them took 19.
- **Taken**: `red_stands_where_crates_unmoved`.
- **Measurements**: `measurements/2026-12-27/standalone-s2081-red-stands/results.md` - of 18 parts run in 7 searches it answers 6, all red when run, 19 of
  72 minutes.
- **Reopens**: a change ejected by a search that took a red so and found not to be the cause.

## A red promotion is not searched at all (2026-12-30, 533 T04)

- **Weighed**: a further attempt after S2032, S2081, 525 T07, S2092 and S2460, not enough because other: each made the search ask less and kept it. The cause:
  the runner had to learn which change is at fault before anybody began to mend.
- **Weighed**: what a red promotion does next: the search as it stood, the search made quicker, or the whole of `staging` given to one builder; what
  tells of a repair that does not come; and whether the old way can be put back.
- **Rejected**: the search, quicker or not. Of 254 red promotions since 2026-12-16, 75 took two or more further runs and 140 ended with nothing
  ejected (533 `agreed.md`). `red_stands_where_crates_unmoved` spared single runs of it (S2081), and the trouble went on.
- **Rejected**: an ejection for lateness, or a newer `staging` taken in: the GM's words are that work arriving faster than it is mended would starve
  promotion. So lateness is told, once, and nothing else is done for it.
- **Rejected**: the search deleted in the same change. The setting `red-promotion` puts it back with no build, until 533 T06 takes both out.
- **Taken**: `red_promotion_given_whole`. Answers RN-078 with `red_promotion_given_whole`. Answers RN-079 with `red_promotion_given_whole`.
  Answers RN-114 with `red_promotion_given_whole`.
  Answers RN-021 with `red_promotion_given_whole`.
- **Measurements**: `specs/open/features/533-red-promotion-fixed-whole/measurements/2026-12-30/t05-before/results.md` - 258 reds, a median of 40.4
  minutes to the whole batch on `develop`, 196.8 at the 90th percentile.
- **Reopens**: the first 20 reds under it take no less than those 40.4 minutes in the middle.

## A finding of promotion's tier review ejects nothing either (2026-12-30, 533 T11)

- **Weighed**: a further attempt after 533 T04, not enough because other: at review-tier `staged-to-develop` a finding still ejected its change, or filed a
  repair of its own kind. The cause: T04 put the one builder where a run ends red, and a review's findings are read elsewhere (`snapshot/review.rs`).
- **Weighed**: the finding given to the one builder as a red is, or the value `staged-to-develop` taken out of the setting.
- **Rejected**: the value taken out. The setting's audit (`docs/process/audits/review-tier.md`) names it as the one to try if the live setting reopens, and
  the fault is in what follows a finding, not in where the review is asked.
- **Taken**: `red_promotion_given_whole`, which now names such findings. The old ends stay under `red-promotion` `search` until 533 T06.
- **Reopens**: an `eject` line of promotion written while `red-promotion` is `builder`.

## Promotion's search deleted (2026-12-30, 533 T06)

- **Weighed**: a further attempt after F533.T04, not enough because T04 kept the search as the way back until one red promotion was mended whole. r785, of
  check-5068, was. The cause: two ways to deal with one red stood in the code, and each change to promotion had to read and test both.
- **Weighed**: the search and its setting deleted, or left standing unused.
- **Rejected**: left standing: a value nobody sets is still read, tested and mended, and would bring back the search the GM asked to be rid of.
- **Taken**: `red_promotion_given_whole`, with no setting beside it. Validation's own search stands as it was.
- **Reopens**: the first 20 reds under the rule take no less than the 40.4 minutes of T04's entry. The way back is then a `git revert` of this task.

## What the cards said of promotion's search (2026-12-30, 533 T07)

- **Weighed**: a further attempt after 533 T04 and T06, not enough because other: they changed what promotion does, and the cards of seven
  decisions still told a reader of a search, ejections and waits that no code makes. The cause: a rule is written on each card that a
  change of the code touches, and a rewrite of the code does not rewrite the cards.
- **Weighed**: where the one rule stands: here, or in a decision of its own.
- **Rejected**: a decision of its own: three cards and the code cite `red_promotion_given_whole` here already, and whoever asks how a red is
  searched has to find here that promotion's is not.
- **Rejected**: the old rules kept with a note that they are past: a card is read as what holds now, and this file keeps what they were.
- **Taken**: `red_promotion_given_whole` alone for promotion, with the builder's way out and in, as 533's `request.md` has it in the GM's
  words. Taken out: `red_suite_run_on_prefix` and `red_stands_where_crates_unmoved`, which ruled parts of promotion's search alone, and the
  look at the second (S2081).
- **Reopens**: promotion searching a red again, or a second mechanism that takes a change out of it.

## The readers of promotion's search deleted in the other crates (2026-12-30, 533 T13, `red_promotion_given_whole`)

- **Weighed**: a further attempt after 533 T06, not enough because other: it followed the compiler's warnings, which stop at a crate's edge. **The cause**:
  the search's lines were read in twelve crates, and only the crate that wrote them was cut.
- **Taken**: each reader and public function with no writer or caller left is deleted, found by `git grep` of its name over `rust/`. Two cards lose their
  words on the search with it: `COORDINATOR_KEPT_AWAKE` (`standstill_owned`, `lane_stall_said`) and `STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle`,
  whose `finding bad commit` is now `checking a red`.
- **Rejected**: the readers kept for the old lines the log still holds: an old line read as standing would call a promotion stuck that nothing holds.
- **Reopens**: a red promotion whose cause the status line cannot name.

## The last readers of promotion's search deleted (2026-12-30, 533 T14, `red_promotion_given_whole`)

- **Weighed**: a further attempt after 533 T13, not enough because other: T13 went by the names T06 had left, and these were found by the writer of each
  row and file. **The cause**: a row of the lane's log is written in one crate and read in others by its keys, which no compiler ties together.
- **Taken**: the brief's line `RED TOO` (S2092), the moot of a repair by a `recheck` row, the repair kind `hand-ins`, the idle watch's `holds` and filed
  task, and the reads of `prefix` in `lane_tier`, `lane_runner`, `lane_snapshot`'s `filings.rs` and `owed_due/mend.rs`. `callers_at_promotion` loses the
  look of S2092, `COORDINATOR_KEPT_AWAKE.promotion_idle` its filed task, `REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed` the red tests run alone.
- **Rejected**: the reads of `prefix` taken out of `make repair-moot` and the pace report too: both read old rows, which still hold 87 moves over a prefix.
- **Reopens**: a commit that tests are owed from read wrongly by `untested.rs` off an old row; replayed over the whole log it was the same at every move.

## A project beside karo takes karo's dispatch where it records none (2026-12-31, S3207, `red_promotion_given_whole`)

- **Weighed**: a first attempt at this trouble. **The cause**: the settings were parted between the two repositories and `lane-dispatch` was
  set in karo's alone, so the map project's repair r1 of check-1 was left to the session (2026-12-31).
- **Taken**: `runner_dispatches` reads karo's record for a listed project whose own names none, the checkout found by the running build's
  `main-checkout`; the builder guard reads the pool of the repository whose tree the brief names.
- **Rejected**: the entry written into the map project's settings: a project added later would again have none.
- **Rejected**: the built-in default turned to `runner`: every scratch repository of the tests would start headless agents.
- **Measurements**: `measurements/2026-12-31/s3207-repairs-started/repairs.sh`.
- **Reopens**: a red promotion in a project beside karo whose repair no builder is started for.

## The batch's review among the reds goes (2026-12-31, F534.T02, `red_promotion_given_whole`)

- **Weighed**: a red promotion that a review's findings made, kept in the rule or taken out. **The cause**: the review of a whole batch, which the words spoke of, is taken out.
- **Taken**: the clause out, and 533 T11's look with it: its three figures counted lines that nothing writes now, each 0 on 2026-12-30.
- **Rejected**: the look kept at 0: it could show nothing.
- **Reopens**: what reopens the entries above.

## No repair for a red that `develop` has mended (2026-12-31, S3312, `red_promotion_given_whole`)

- **Weighed**: a further attempt after S3297, not enough because it mended the prefix of a blocking hand-in alone. **The cause**: a snapshot was
  taken of `staging` as it stood, and nothing asked whether it held the code `develop` holds; a red was then given to a builder unasked.
- **Taken**: `staging` takes that code in before a snapshot is taken, and one that cannot merge with it is held for its builder with no check run.
  Where `develop` took code during a red run, the red checks are run once more with it, and no repair is filed where all pass.
- **Rejected**: every red asked again with `develop`'s code: a snapshot that already holds that code would only run the same red twice.
- **Rejected**: the snapshot promoted on that second pass: what else the new code changes was not checked, and the next snapshot checks it whole.
- **Measurements**: `measurements/2026-12-31/s3312-snapshots-without-the-mend/results.md`.
- **Reopens**: a repair started for a red whose mend `develop` held when it was filed.
