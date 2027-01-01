## No batch goes to `main` past a red that `main` has (2027-01-01, S3657, `develop_asked_first`)

- **Weighed**: a further attempt after 477 T31, not enough because left by plan: it was held for the reviewer, withdrawn, and nobody decided it (RN-096).
- **Rejected**: a batch landed past such a red. `main` would stay red and each later batch meet it again. The hold it saves was 24.4 minutes in lane-253 and 15 in lane-568, the one
  other the lane's log names (r601, 2026-12-17).
- **Taken**: the red is mended within the batch, by 534's FR-014 to FR-017, which the GM approved on 2026-12-30: nothing is searched for or put out, one builder mends it, and the batch goes to
  `main`. Until then the hold stands, and it stops only `main`: promotion to `develop` waits for no such repair. Lines no test reaches are listed as known in 534's first batch.
- **Reopens**: with 534 built, a batch held over an hour (GUESS) for a red of `main`'s.

## The state at the change asked too (2026-12-27, S2139)

- **Weighed**: a further attempt after 527 T05, S108, 499 T04, 477 T194 and 497 T44, not enough because the rule was too loose: the first three
  asked only what stood before the change, where a red that a later change brought is green too, and the last two asked no run.
  Asked at the change for crates' tests alone, or for every placed unit; and the later changes searched by the snapshot's whole checks in
  the usual order, or by the red's own runs with the likely ones first.
- **Rejected**: crates' tests alone: a later change that alters a check's rule does the same to whoever edited the file.
- **Rejected**: the whole checks, where a short run answers the red: each prefix would cost minutes, for a red of one crate.
- **Rejected**: the likely changes alone: a test may read what no manifest names, so the others are searched after them.
- **Taken**: `prefix_before_asked`, widened in promotion and validation. In promotion `check-3716` had put out 498 T07 for a red of 509 T19's,
  and `check-4258` put out S1059 for one of S1772's. Validation's gap was read in the code, and not seen to happen.
- **Reopens**: a change ejected or refused by promotion or validation for a red that a later change of the set brought.

## A batch red only where `develop` is (2026-12-27, 525 T04)

- **Weighed**: a further attempt after S2032 and S2093, not enough because other: their hold spares a red snapshot run twice, and
  held with it work that the red says nothing against. As before, held until `develop`'s repair is in; promoted where every failed test fails on `develop` by name; or by name and by
  what it said, figures aside. And whether an open repair of such a red still holds the snapshots after it.
- **Rejected**: held: no change of the batch brought the fault, and none mends it by waiting.
- **Rejected**: by name alone: a test over a list of files fails on both sides, and in `check-4091` and `check-4092` the lists differed.
- **Rejected**: by every word but figures: `check-4060` and `check-4257` failed the same but for a clock time and a scratch path.
- **Rejected**: held after it: the next batch would wait for the same fault. It is held where the batch's own failure cannot be told from
  `develop`'s, since nothing would be put out and each snapshot would be red again.
- **Taken**: `develop_red_promoted`, and `known_red_not_run_again` narrowed by it. `main` still waits for the repair.
- **Reopens**: a batch promoted with a failure that `develop` did not have; or a red of `develop`'s carried by promotions for a day.

## A failure whose cause is gone (2026-12-27, 525 T05)

- **Weighed**: a further attempt after 501 T03, 501 T59, 501 T60, 519 T31, 525 T01, 525 T02 and 525 T04, not enough because the rule was too loose: `develop` was asked, and its
  pass blamed the batch though the cause might have gone since; the rerun comes seconds after the failure, and a longer cause fails it twice.
- **Weighed**: a failed test that `develop` passes charged to the batch, or run once more on it. And `develop` asked after the run, in it
  by stopping the batch's compiling, from the programs of the last promotion, or beside it in a second tree.
- **Rejected**: charged as before: in check-4001 the machine was mended between the batch's run and `develop`'s, and a pass was read as
  the batch's fault (the three cases held batches about 32, 8 and 10 minutes, observed 2026-12-25, method: the lane's log).
- **Rejected**: after the run: three of 42 answers came later than ten minutes after the failure: 12.2, 16.8 and 17.9.
- **Rejected**: the compiling stopped: what is half compiled is lost, and every true failure pays. The kept programs: they would have been
  `develop`'s own in 11 of 43 asks.
- **Taken**: `asked_again_after_develop`, and `develop_asked_first` in a second tree, `check-develop`. Its build directory is emptied past
  6 GB (a GUESS). Of 87 asks in the first tree none took over ten minutes, 33 about a crate not asked about before among them: median
  1.0, longest 7.58 (observed 2026-12-27, method: `minutes` of the lane's `probe` rows).
- **Reopens**: a batch promoted so after which `develop` fails a test it had passed; or `after` above ten minutes, or no answer, in more than one of
  20 `asked-develop` rows: then the second tree is built after each promotion.

## The tip asked beside the search (2026-12-27, 525 T07)

- **Weighed**: a further attempt after 497 T44, 519 T29, S1788, S120 and S2081, not enough because other: they say when `staging`'s tip is asked and which prefixes
  need no run, and the search stood still while it was asked. The whole crate or its failed tests; and before the search, between its prefixes, or beside them.
- **Rejected**: the whole crate: a test that failed twice failed alone, so its name is enough. What it gives up is a second failure of
  that crate which the first hid: the next snapshot runs every changed crate whole, so none reaches `develop` by it.
- **Rejected**: the search kept waiting: a tip still red, 33 of the 50 answers, cost 40.9 minutes that changed nothing.
- **Rejected**: the prefix under way stopped as the tip passes: a green one moves `develop`, and half a build is lost.
- **Rejected**: a repair or an open task asked by name too: a green closes those, so their crates are run whole still.
- **Taken**: `mended_red_ends_search`, its tests asked by name in the second tree beside the search. A change is put out only after the answer.
  50 such questions took 84.9 minutes from 2026-12-24 to 2026-12-27 (observed 2026-12-27, method: `minutes` of the lane's `recheck` rows with no
  repair and no task).
- **Reopens**: a change put out though the tip passed its failed tests; or searches that a pass ends later than they would have ended waiting, more often than a
  red answer spares them the wait.

## The second tree's size follows what it was built to (2026-12-27, S2216)

- **Weighed**: when the build directory of `check-develop` is emptied. At 6 GB (525 T05's guess) its first build had already filled 96% of that; once past it, a build as large
  would end past it again, and be made anew at each start of the runner, 25 to 99 a day.
- **Rejected**: a larger fixed size: the next growth of the code meets it again.
- **Taken**: `develop_asked_first` stands as it is. The directory is emptied past twice (a GUESS) what it held once built, which the lane keeps with the mark that it was built.
- **Reopens**: more than one `develop-built` row with crates in a day.

## A repair closed with nothing tested (2026-12-28, S2318)

- **Weighed**: a further attempt after 489 T77, 501 T72 and S1788, not enough because a plain bug: `check-4441`'s repair r752 was closed in 23 seconds
  on a pass of the crate's folder, given to `make` as if it were a check, and `check-4442` was red in the same test. Which of a part's units are
  checks told by the snapshot's own red checks, or by the unit's form; and whether a pass of `make` with no recipe counts.
- **Rejected**: by the unit's form: a red of a new kind would be read wrong again.
- **Rejected**: that pass counted, with the units alone told apart: the next name that is no check would close a repair too.
- **Taken**: `mended_red_starts_no_builder` stands as it is. A part keeps the checks its snapshot was red in, and in promotion a run in which
  `make` had no recipe for a word is red.
- **Reopens**: a repair closed as passing on `staging`'s tip by a run in which no test and no check ran.

## A failure met before its mend (2026-12-28, S2087)

- **Weighed**: a further attempt after 489 T77, 501 T72, S1788 and 525 T01, not enough because a plain bug: 525 T01's report read every attempt
  of the batch and told each as the whole batch's. The others ask `staging`'s tip, for a repair alone, and a pass there proves nothing of a test
  that fails now and then. `check-4217` failed a test in the prefix 80d15f0206, which lacks S1994's mend 27ccf7b2cf; S2079 was filed for it, named
  the mend among the likeliest causes, and told one failure as two. Which mends count: a change of the batch, or any on `staging`.
- **Rejected**: the batch's changes alone: a mend handed in as the batch ran leaves the same needless task.
- **Rejected**: a withdrawn task counted as closed: it mended nothing. S2079 itself was withdrawn.
- **Rejected**: a closed task of the test ending every later report: a failure in a run that holds the mend shows that the mend was not enough.
- **Taken**: `failed_test_run_again_alone`, each case by the commit its run was at, which the lane's row of the attempt names. A failure
  that a mend answers keeps its row, with why no task was filed.
- **Reopens**: a task filed for a failure whose run lacked the change that closed the test's earlier task; or a failure passed over so whose test then
  failed in a run that held the mend.

## Promotion shut in by its own tool (2026-12-28, S2460)

- **Weighed**: a further attempt after 503 T58 (`BUILDER_STEP_WEIGHED`), S2197, S2032, S2093, S1251 and S2428 (`TESTS_DECIDE_ON_VALUES`), not enough because other: each mended one way to stand still,
  and none asked whether a red could end at all. `develop`'s build of the tools judges a snapshot, and `develop` takes nothing red, so a mend of the
  tool waits behind its own red. check-4460 was red for a list compiled into `l7r-rust`, check-4461 for a row that no reader had seen, with no test failed in
  either; check-4462 for that list again and for 115 failed tests of `task_tick`. `develop` stood from 13:38Z. check-4134 and 4310 were `develop`'s build looking for a file where
  the snapshot had moved it. The GM: "it looks like promotion
  has been stuck for over an hour, huh?" The cause: what judges a snapshot is older than the snapshot, and any fault it names holds everybody.
- **Rejected**: the snapshot's own build of the tools: each run would build them first, and a tool broken on `staging` would judge itself.
- **Rejected**: every red without a failed test let through: a crate that does not build fails none, and `taken-ids` and `reverts-develop` keep
  wrong work off `develop`. The check itself says what holds, never the lane by the check's name or words.
- **Rejected**: `make develop-fix` run by promotion itself: which commit is the mend is a judgment.
- **Taken**: `no_test_red_filed`, `limits_read_from_tree`, `standing_red_told_with_fix`.
- **Reopens**: `develop` without code for over an hour while a change waited; or a task filed by `no_test_red_filed` open 24 hours after.

## A git that gave no answer (2026-12-28, S2612)

- **Weighed**: a further attempt after S2087, not enough because a plain bug: any failure of `git merge-base --is-ancestor` was read as "the run did not hold the mend", so a
  failure was passed over with no task, though S2087 said such a case is filed. `red/stands.rs` read a red snapshot the same way. Read in the
  code, then shown by a test at each site; not seen in the lane's log. Whether every site that asks so is changed, or those where the wrong answer loses something.
- **Rejected**: every site: elsewhere no answer already leads to a refusal, a wait or a run more. In `waits.rs` "came after the revert" is
  the answer that charges no sound dependent with a red, and three tests hold it.
- **Rejected**: git asked again until it answers: a commit that is gone never answers, and the task filed costs less than a fault lost.
- **Taken**: `failed_test_run_again_alone` and `mended_red_starts_no_builder` stand as they are. That a run lacks a commit is taken on git's own word alone.
- **Reopens**: a failure passed over, or a red joined to a repair handed in since, whose run's commit git could not read.

## A red prefix ended as the tip passes (2026-12-30, S2503)

- **Weighed**: a further attempt after F525.T07, S120, S1788, 519 T29 and 497 T44, not enough because other: they say when `staging`'s tip is asked, and its
  answer was read between prefixes alone. F525.T07 turned down stopping the prefix under way, since a green one moves `develop`; a prefix that has
  shown a red can move it nowhere, so that reason does not cover it. The cause: the search takes in nothing while a check runs.
- **Rejected**: every prefix stopped: check-4460's prefix 11 ended green 18 minutes after the tip's pass, and `develop` moved to it.
- **Rejected**: a `FAILED on` line read as the red: the crates' are printed at the check's end, so it comes no sooner.
- **Taken**: `mended_red_ends_search`: a quick check red before, or a test that failed twice, is a red shown.
  Of the four prefixes of 2026-12-28 this spares about 10.6 of 33.9 minutes: check-4457 7.0 of 7.0, check-4462 3.0 of 13.6, check-4463 0.6 of 10.7,
  check-4461 0 of 2.6 (measured 2026-12-30, method: the tips' and prefixes' attempt files' last writes, and the times in the names of the
  first failures' kept outputs). The rest passes before the prefix shows any red: S3056 can reach check-4462's 10.5 minutes of it, and no task the
  12.7 of check-4463 and check-4461, whose snapshots were red in `builder-steps` alone.
- **Reopens**: a check stopped so that is read as a red; or prefixes that go on past the tip's pass for minutes and then prove red.

## A prefix asked the red crates it changed first (2026-12-30, S3056)

- **Weighed**: a further attempt after S2503, not enough because other: it ends a prefix that has shown its red, and a prefix shows it only at the
  end of the whole check. Which red crates go first: all of them, or those the prefix changed.
- **Rejected**: all of them on every prefix, as the task asked: of 110 prefixes in 38 searches from 2026-12-23 to 2026-12-29, 63 were green, and
  their whole check never asked 46 of the 85 red crates. It would add up to 134 minutes there and spare about 41 on the 47 red ones.
- **Rejected**: the crates it changed alone, the rest left unasked after a red: the change is charged by the crates its prefix's output shows, so
  one left out would be searched for again.
- **Rejected**: these runs with `KARO_RUST_FRESH=1`: the whole stands on a kept green, and 8 green crates would be run again for it.
- **Taken**: `mended_red_ends_search`: first the red crates whose own files the prefix changed; once one is red, the other red crates that rest on its
  changes and the red suites, and no whole. 29 of the 47 red prefixes had such a crate red: about 29 of their 121 minutes, or 4 a day
  (measured 2026-12-30, method: the `run` rows with their attempt files, a crate's run taken at its median in the `recheck` rows or 1.2 minutes,
  and no longer than the whole; the prefix's files by `git diff` from the last `moved` row's commit).
- **Reopens**: a change charged with less than its red for a crate its prefix was not asked; or first runs that are green more often than red.

## Promotion charges no change with a red (2026-12-30, 533 T07)

- **Weighed**: rule by rule, what still holds now that promotion's search and ejections are deleted (533 T06), by who cites each in the code:
  the rules of promotion's search kept beside validation's, or taken out.
- **Rejected**: kept: eight rules told a reader of prefixes, charges and waits that no run of promotion's makes.
- **Taken**: taken out `develop_red_promoted`, `known_red_not_run_again`, `absence_not_charged`, `moving_suite_red_run_again`,
  `known_red_charged_once`, `mended_red_ends_search`, `mend_tried_before_ejection` and `standing_red_told_with_fix`, with the looks at them
  (S3056, S2503, S2032, S2093, F525.T04, F525.T07): what they counted has no writer left. A red that `develop` has too is now mended with the
  rest by the one builder.
- **Taken**: `develop_asked_first`, `prefix_before_asked` and `mended_red_starts_no_builder` in validation's words alone, as its code has them.
  What promotion still asks of a failed test stands in `failed_test_run_again_alone` and `asked_again_after_develop`.
- **Reopens**: a red promotion whose builder finds nothing to mend, in more than 1 of 10 (a GUESS).

## Promotion reads a failed test of any language from the one form of answer (2026-12-31, 532 T55, `failed_test_run_again_alone`)

- **Weighed**: a first attempt at this trouble. **The cause**: promotion knew which test failed by the words that the Rust runner prints, so the red
  of any other runner named no test: none could be run again, asked of `develop` or filed (532 T13, read in the code).
- **Taken**: a project's own command runs its tests, and its answer names those that failed (`rust/gate/crates/lane_tier/src/snapshot/listed.rs`).
  A failed test is run again at once whatever the language: by the Rust runner itself, and by the lane for a command that does not.
- **Taken**: the Rust runner's answer reads its failed tests off the harness's own list: read off lines taken out before, `check-5107`'s red said
  `broke` though its tests had failed twice.
- **Taken**: a pass that does not answer for its tests, and a project that lists no command for them, are red, since nothing would show that the code
  was tested.
- **Rejected**: a new key in `build.toml` for how a test is asked by name: the tools running now refuse a key they do not know, and would have
  held the very change that adds it. `--again` is a fixed word, which a wrapper round a runner can take.
- **Rejected**: a reader for each runner's words: it would know those someone thought of (FR-027).
- **Reopens**: a red of promotion that names no failed test though one failed twice, or a green run refused for want of an answer.

## A red in any language is asked of `main` by the answer its command gives (2026-12-31, S3265, `develop_asked_first`)

- **Weighed**: a first attempt at this trouble; 532 T55 did the same for promotion and left validation. **The cause**: validation knew a
  package, a red and a failed test by Rust's own signs, so another language's red named no package, and one failed test passed for another.
- **Taken**: the project's settings say what a package is and which program checks it, and the one form of answer says what failed. A test
  is known by its package and name where no line of Rust's names it.
- **Taken**: validation's lint of what changed is that project's lint over all of its packages, since its command takes no commit to start from.
- **Rejected**: every red read from the answer, Rust's too: its Phase lines tell a file no test reaches from a failed run, and the answer does not.
- **Measurements**: `measurements/2026-12-31/s3265-validation-answers/validation.py`.
- **Taken**: of the notes judged again (S3625): Answers RN-096 with `develop_asked_first`.
- **Reopens**: a change put out for a red of another language that `main` has too.
