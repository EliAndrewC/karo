## A hand-in that goes on after a stop asks for a guard's suite edited since (2027-01-01, 535 T08, `green_confirmed_at_hand_in`)

- **Weighed**: a first attempt at this trouble: 516 T01 and S3298 are of a crate's green. **The cause**: a resume asks for the crates edited since the stop, and a suite is in none.
- **Taken**: `unsuited` in `confirmed.rs` refuses it with no green of `make builder-checks` over the files that make the suite owed. A first hand-in asks nothing new: its green of the whole tree holds its suites.
- **Rejected**: the hand-in reading `builder-suites`, the suites' own lines: a second record of one green.
- **Rejected**: a repair asked for the suites its files owe: it runs the red one it mends, and promotion the rest.
- **Reopens**: a promotion red on a suite whose own files were edited after a hand-in's stop.

## How long each stage should take is written down in one place (2027-01-01, S3651, `correctness_at_promotion`)

- **Weighed**: a further attempt after 530 T06 and S3630, not enough because a case was left: they marked RN-161 on the stages and on what judges them, and nothing gave the GM's "what are the times we expect those tests to take?" a number a reader could find. **The cause**: the answer of 2026-11-28, 2 to 4 minutes to `develop` and 3 to 15 to `main` (a GUESS), stood only in F461's `request.md`.
- **Taken**: a table in `why.md`, each stage with its expected time and the place that holds it. Answers RN-161 with `correctness_at_promotion`.
- **Rejected**: an estimate of a whole validation by the blind reader of `expected_time_blind`: its largest size ends at ten minutes, and each step of a validation is held to its own.
- **Rejected**: the numbers on the card: they move, and the card is read at every launch that touches the rule.
- **Reopens**: one of the three places giving another number than the table; or the first validation that moves `main` showing the hour wrong.

## `land_carry` and `land_run` are not tested with every change below them (2027-01-01, S3314, `callers_at_promotion`)

- **Weighed**: a further attempt after S1991, S2092 and S2357, not enough because a case was left: a crate whose tests drive a whole hand-in or landing breaks through
  a function that did not change (r744, r751). **The cause**: the pick reads the names of altered public items, and such a crate names none.
- **Taken**: nothing is built; validation meets them, or the next promotion that tests the crate. The pick was built, tried and taken out: it adds 1.16 crates a
  promotion, in 111 of 165, 44 to 81 minutes a week. The two breaks cost about 10 minutes each, and none was seen from 2026-12-28 on. `earlier_only_if_develop_breaks` asks for more.
- **Rejected**: a list of the crates the two breaks came through: still 55 and 51 of 165 promotions, and it fits those two alone.
- **Rejected**: the calls followed further (S2092).
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2027-01-01/s3314-driven-whole/results.md`.
- **Reopens**: five or more such breaks of `develop` in a week, or one that holds promotion for an hour. This takes the place of S1991's "more than 1" for these two crates.

## A suite is chosen by the compiled code of the other hooks it starts (2027-01-01, S3317, `correctness_at_promotion`)

- **Weighed**: a further attempt after S2882 and 535 T02, not enough because a case was left: they settled when a chosen suite runs, and none asked about a suite that starts
  other hooks. **The cause**: the pick read a suite's own guard's module alone. 532 T49 changed escalation-hooks in check-5100; `guard-log.sh`, which starts every guard, was
  red for it in check-5107, in another's batch. No change of the gate's Rust chose any suite.
- **Taken**: a suite that starts its guards by a computed name is chosen by each guard it names, and a suite by the gate's crates and modules behind the words that it or its script hands
  `karo-gate.sh`, by their names and the programs' own tables. The words are read after its path, a function that
  calls it or a variable set to it, and `karo-guard deps --check` asks six such pairs of the real tree: 535 T18 put a wrapper around the call while this was built. It is read from the code, so no list is kept. On older tools it is put off and owed, as a guard's own is. By a replay of 41
  promotions its first form costs 1.2 suites a promotion; what the later parts add was not measured.
- **Rejected**: every change under `rust/gate/` choosing all these suites: a gate's suite asks a few crates. Only `sync-with-main.sh`, held to every script, is chosen by most.
- **Rejected**: every suite that names a guard: `parts.sh` has four as words of its fixtures.
- **Rejected**: a list of such suites by hand: `HOOK_SUITES_RUN_BY_CHANGE.derived_from_code`.
- **Measurements**: `measurements/2027-01-01/s3317-driven-code/results.md`.
- **Reopens**: a suite red for code it starts that an earlier promotion took, where the pick did not name it: a crate that the word's own code calls in turn, say.

## Validation is told week by week, and the tests of crates built on a changed one stay with it (2027-01-01, S3632, `dependents_at_validation`)

- **Weighed**: a first attempt at this trouble: no report told whether validation gets worse, nor what it is the first to find in a crate built on a changed one; S1991 counted promotion's repairs and
  said that validation's reds were not read. **The cause**: `make validation-report` told one stretch of time and nothing beside it.
- **Taken**: the report also tells the last five weeks, and the crates first red there by what the batch changed; questions V8 and V9 of the daily checklist read them. The rule is unchanged: 9 such
  crates in 24 days, 6 h 24 min until `main` moved, against some 190 hours of builds and tests spared, reckoned. The week with 4 was over the threshold of its time, more than 3, and the one with 3 was not; all came before S1991 made promotion test the crates
  that name an altered item. Answers RN-051 with `dependents_at_validation`. Answers RN-175 with `dependents_at_validation`.
- **Rejected**: a report of its own: the daily reviewer reads this one already.
- **Rejected**: reading why each crate was red: the kept logs say what failed, not whether the change did it. Each is listed with its batch.
- **Measurements**: `measurements/2027-01-01/s3632-validation-weeks/results.md`.
- **Reopens**: more than one such crate in a week once validation runs again, which is the threshold of `docs/process/audits/builder-dependents-tests.md`; builders ran these tests until 2026-12-23, so the count so far is kind to the rule.

## A changed guard's case table is run by its builder, named or not (2027-01-01, S3716, `earlier_only_if_develop_breaks`)

- **Weighed**: a further attempt after S3436, not enough because a case was left: the four tables became Rust tests of `rust/guard`, which a
  builder who changes a guard does not name. **The cause**: `CRATE=` picks the tests run, and the table stands in a crate built on the code.
- **Taken**: `reaching.rs` runs a crate's `case_tests` where a `src/guards/` file of its `tests_of` changed.
- **Rejected**: the shared modules of `tests_of` too: they would compile the whole guard crate for most guard work.
- **Reopens**: promotion reds on a table for a shared module's change, more than once a week (a GUESS).

## Small changes counted again: the builder's compile is the largest step left (2027-01-01, S1866, no rule changed)

- **Weighed**: under ten code lines, 11.3 minutes from take to hand-in against 21.6 (S1831). `make builder-checks` is 26% of it; compiling is nearly half of that, its largest part the changed crate's tests.
- **Taken**: S3776, for the first such compile, which starts from nothing in some four of ten cases.
- **Rejected**: warming idle trees, taken out on the GM's word; cutting the dearest crates, which S2237 found no cut helps.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2027-01-01/s1866-week-again/results.md`.

## A hand-in makes no build where there is none (2027-01-02, S1279, `green_confirmed_at_hand_in`)

- **Weighed**: a further attempt after 516 T01, not enough because a case was left: with no build of any kind, `KARO_GATE_AS_BUILT` compiles. **The cause**: it asks for the build there is, and does not forbid making one.
- **Taken**: the hand-in's two calls of the tree's launcher, for the lists and for the format, also say `KARO_GATE_NO_BUILD`. The lists then refuse, naming `make builder-checks`; the format goes to the commit's hook.
- **Rejected**: the launcher never building under `KARO_GATE_AS_BUILT`: `make builder-checks` asks by it too, and is what makes a new tree's first build.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2027-01-02/s1279-hand-in-builds/results.md`.
- **Reopens**: a build logged inside `make builder-done`.
