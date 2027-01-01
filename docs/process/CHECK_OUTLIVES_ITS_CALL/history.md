## The lock file cargo writes is no moved code (2026-12-29, S2894, `unread_edit_stops_no_run`)

- **Weighed**: a further attempt after 494 T95, 497 T15 and 511 T84, each of which took one thing out of what reads as an edit. Not enough,
  because a plain bug: cargo writes `rust/Cargo.lock` as a check compiles, and no test had a check write it.
- **Taken**: `rust/Cargo.lock` in `unread_edit_stops_no_run`. The manifests it is written from stay code.
- **Rejected**: the lock file left out of the key altogether: after a `cargo update` alone, the old answer would be given.
- **Rejected**: each start of cargo said as the checks' own rewrite (`own_writes.rs`): an edit made while it compiles would be said to be
  cargo's.
- **Reopens**: a check started over with nothing changed but what the check itself wrote, or a green given for an older lock file.
- **Measurements**: the runs ended before their compile did, and asked again.
  - `measurements/2026-12-29/s2894-lock-moved/` - 13 of 1160 runs in 16 hours, a manifest edited before them and no code after.

## A red promotion's repair is followed as a hand-in is (2026-12-30, 533 T08, `hand_in_followed`)

- **Weighed**: a further attempt after 497 T14 and 500 T89, not enough because `make promotion-fix` came after them (533 T02) and no list of
  the long makes had it: follow it as a check is, its output kept; as a hand-in is; or run it in the background for two hours.
- **Rejected**: as a check: it commits its tree and moves `develop`, so an edit would end it, and an old answer would stand for a new run.
- **Rejected**: the background: a headless builder's is stopped at 10 minutes, its run lost (`background.rs`).
- **Taken**: `hand_in_followed`, in the script, its guard and the target's own recipe. The bounds and the reading of a held tree that know a
  hand-in know it too: a run gone on without its builder is no tree standing idle.
- **Reopens**: a repair begun anew after a cut call, or two of them over one tree.

## One step over named crates is followed too (2026-12-31, S3401, `run_followed_not_restarted`, `long_make_foreground`)

- **Weighed**: a further attempt after 497 T64, 500 T89 and S123, each of which added the targets then seen to lose a run. Not enough, because
  a case was left: `rust-recheck` was written for the lane, and builders came to run it by hand. `hooks-test` and `doc-checks`, cut so too, are S3406's.
- **Taken**: `make rust-recheck` in the script, its guard and the two other lists of a builder's long makes. Its `STEP` is part of the
  key, given as a word or in the environment. The lane's own runs of it stay `make`'s.
- **Rejected**: the stopped call's line telling the builder to use the background, as the task asked: a headless builder's background run is
  stopped at 10 minutes, and `long_make_foreground` turns it to the foreground. The line says that the same command follows the run, however
  many calls that takes.
- **Rejected**: every make held unless it is named as writing: one missing from that list would be answered with an old output and its work
  never done.
- **Reopens**: a cut call of `rust-recheck` whose next ask begins anew with the code unmoved, or an answer given for another step.
- **Measurements**: the builders' calls of it, and those cut.
  - `measurements/2026-12-31/s3401-recheck-cuts/` - 4 calls cut and their run lost, of 31 since 2026-12-28.

## A lint fix is followed as any check is (2026-12-31, S3372, `run_followed_not_restarted`)

- **Weighed**: a further attempt after 468 T263, 489 T68, 497 T64, 500 T89, S123 and S3401, not enough because a case was left: `lint-fix`, as a
  target that writes. `crate-checks` makes the same writes in its first step and was followed, once the checks said their own rewrites.
- **Taken**: `lint-fix` in `run_followed_not_restarted`, and its exceptions in `long_make_foreground` and in the cut of a wait gone. A test holds
  every make of `LONG` to be one that is followed.
- **Rejected**: a longer limit for its call: the harness sets it, and a call that long outlasts the builder's prompt cache.
- **Rejected**: one crate a call, as a rule: it gives up the joined pass of a family (`COMPILER_PLACES_SHARED.builds_joined_by_family`).
- **Reopens**: a `make lint-fix` of a builder lost with its call, or begun anew on code nothing but itself moved.
- **Measurements**: the builders' calls of it, and those cut.
  - `measurements/2026-12-31/s3372-lint-cuts/` - 14 calls cut and their run lost, of 48 since 2026-12-28.

## A hook suite and the document checks are followed too, and never kept (2026-12-31, S3406, `run_followed_not_restarted`)

- **Weighed**: a further attempt after 489 T68, 497 T64, 500 T89, S123, S3401 and S3372, not enough because a case was left: two makes builders
  run by hand, in no list of those followed. **The cause**: a make ends with its call unless it is named in the script, and each was named
  only once a cut call had lost a run of it.
- **Taken**: `make hooks-test` and `make doc-checks` in the script and its guard. What a suite's name or a base in the environment says is
  part of the ask, so two suites are never one.
- **Rejected**: a builder kept from running them: one suite is the edit loop of the hook being changed (`static_runs_hooks/order.rs`), and only 3
  of 103 calls were cut.
- **Rejected**: their output kept for the next ask: it hangs on the host, the repository's stamps and the tools in use, which the key does not hold.
- **Rejected**: `hooks-test` in `long_make_foreground`: the run of every suite is refused in the foreground, so the rewrite would meet that refusal.
- **Reopens**: a cut call of either whose next ask begins anew with the code unmoved, or an answer given for another suite.
- **Measurements**: the builders' calls of them, and those cut.
  - `measurements/2026-12-31/s3406-suite-cuts/` - 3 calls cut and their run lost, of 103 since 2026-12-28.

## The follow of a cut check is left as it is: its minutes are the check's own (2027-01-01, S3500, `run_followed_not_restarted`)

- **Weighed**: a further attempt after S3401, S3372 and S3406, or none: 219 min of 18 long tasks were told as waits, with 150 makes cut.
- **Rejected**: shorter targets or another way to follow. 72 makes asked again at the next call stood 6.9 min between the calls in all, and no run was
  seen lost on unmoved code. What is left is compiles, tests and the builders' own timings, which S3259, S3275 and S3501 hold.
- **Taken**: nothing here. The time report names what a wait was for (`TASK_USAGE_LOGGED`), so that the next count need not read transcripts.
- **Measurements**: `measurements/2027-01-01/s3500-waits/results.md`.
- **Reopens**: a count by its script where the gaps between a cut and its next ask pass 5% of the time of the cut makes.

## A scratch build is followed too (2027-01-01, S3616, `run_followed_not_restarted`)

- **Weighed**: a further attempt after 489 T68, 497 T14, S123, S3401, S3372 and S3406, not enough because a case was left: `scratch-build`, a
  build of what stands outside the tree, whose code the script did not know how to read.
- **Taken**: `make scratch-build` in the script and its guard. Its code is a listing of `DIR`; its words, `TARGET` and cargo's settings are its
  ask; it is followed and never kept. An optimized one is still counted as a trial.
- **Rejected**: the tree's code as its code: an edit of the copy would follow the run of the old sources.
- **Rejected**: its output kept for the next ask: the toolchain and a path dependency outside `DIR` are no part of the listing.
- **Reopens**: a cut call of it whose next ask begins anew with `DIR` unmoved, or an answer given for other sources or settings.
- **Measurements**: the builders' calls of it, and those cut.
  - `measurements/2027-01-01/s3616-scratch-cuts/` - 9 calls cut and their run lost, of 67 since 2026-12-28.

## A count, a report and a filing are followed too (2027-01-01, S3644, `run_followed_not_restarted`)

- **Weighed**: a further attempt after 489 T68, 497 T64, 500 T89, S123, S3401, S3372, S3406 and S3616, not enough because a case was left:
  `split-count`, `task-time` and `task-add`, three makes that are no check, were in no list of those followed. **The cause**: a builder asks a
  long make as `timeout 170 make ...`, which is safe only for a followed one; for any other the `timeout` ends the run. Seven of the eight
  stopped runs since 2026-12-30 were so, and one by the builder's own stop (`measurements/2027-01-01/s3644-count-cuts/`).
- **Taken**: the three in `scripts/gates/last-run.sh` and its guard, each asked alone, never kept, and told as it ran. A `task-add` reads as
  one code whatever moves, so no edit stops its writing; an ask after it ended is refused by `task_add/twice.rs` for the same title.
- **Rejected**: the call's `timeout` taken off before these: the run would still end with the harness's move and stop, and with a builder's own stop.
- **Rejected**: a followed green asked once more where `specs/` moved, as a check is: a filing writes there itself and would be asked twice.
- **Reopens**: a run of one of the three ended with code 143 in a builder's tree, or a filing made twice by two asks.
- **Measurements**: the event log's phase lines and the builders' calls.
  - `measurements/2027-01-01/s3644-count-cuts/` - 8 runs ended with 143 of 957 since 2026-12-30.

## An optimized build of the tree is followed as a scratch build is (2027-01-01, S3682, `run_followed_not_restarted`)

- **Weighed**: a first attempt at this trouble: `make optimized-build` is new, takes some 2 minutes under load, and a call ends at 3. **The cause**: what a cut call started ended with it.
- **Taken**: followed and never kept, as `hooks-test` is: it builds on what develop's refresh compiled last, which is no part of the tree's code.
- **Rejected**: keeping its output: the same words on the same code build on another base once develop moves.
- **Reopens**: a build of it lost with its call, or answered from an older run.
