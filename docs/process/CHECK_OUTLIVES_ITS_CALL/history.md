## A check runs apart from its call (2026-12-18, 489 T68, with 489 T97)

- **Weighed**: the check run inside the builder's call, with a longer limit; or in a session of its own, held by the checks' recipes or by
  the stand-in `make` a builder's call is given.
- **Rejected**: a longer limit: the harness gives none past the one already asked for.
- **Rejected**: the recipe of `builder-checks`: `crate-checks` and `rust-test` would not have gained it, and the lane's and tiers' runs, which
  have no such limit, would have changed.
- **Taken**: `run_followed_not_restarted`; and of `ended_on_moved_code_alone`, that a run no call follows is stopped once its code moved.
  Answers RN-235 with `run_followed_not_restarted`.
- **Reopens**: a same-command rerun after a stopped call that starts the check from its beginning, the code unmoved.

## What a check does not read stops no run (2026-12-19, 494 T95, on the GM's words in it)

- **Weighed**: any file of the tree moves a run, or only what the check builds from; and what then becomes of its answer.
- **Rejected**: any file: a builder's plan section, written beside its check, started the check over.
- **Taken**: `unread_edit_stops_no_run`, the green asked once more; and, for
  `run_followed_not_restarted`, an end no call read given once, and one wait, `timeout 170 make ...` repeated.
- **Reopens**: a check started over within a day with nothing it reads changed, or an old answer given for changed code.

## A pass vouches for its own crate alone (2026-12-19, 494 T72)

- **Weighed**: which moved files are a check's own rewrite: all that moved during a clippy pass, its wait for a slot included; none, where a
  pass rewrote anything; or its own crate's sources, once it has its slot.
- **Rejected**: all: a repair was given the old red for code it had mended while the pass waited.
- **Rejected**: none: a cut `crate-checks` would start over after each of clippy's own fixes.
- **Taken**: the crate's own sources, in `ended_on_moved_code_alone`.
- **Reopens**: a red or a green shown for code it did not read.

## The hand-in is followed as a check is (2026-12-20, 497 T14)

- **Weighed**: a hand-in left to its call; followed as a check is, stopped once the tree moves; or followed whatever moves.
- **Rejected**: left to its call: one was cut twice and ended at its third run.
- **Rejected**: stopped once the tree moves: it lays the work onto `staging` itself.
- **Taken**: `hand_in_followed`.
- **Reopens**: a hand-in started again while the first still ran, or a builder told of one that was not its own.

## A code that cannot be read has not moved (2026-12-20, 497 T15)

- **Weighed**: a failed reading and a moved merge base taken as moved code, or not.
- **Rejected**: taken as moved: two checks were ended so, their files unchanged. For the first a failed git call is the likely cause, not a
  proved one.
- **Taken**: `ended_on_moved_code_alone` as it stands, and the merge base in `unread_edit_stops_no_run`.
- **Reopens**: as 494 T95's entry.

## A check outlives its builder too (2026-12-20, 497 T38 and 497 T66)

- **Weighed**: crates in another order as another check or the same; and the next builder left to find the last green or told of it, in the
  runner's prompt or in the brief's own block.
- **Rejected**: another check: a third builder ran the second's green whole again, 130 minutes.
- **Rejected**: the brief's own block: its longest kind stands close to the block's 2,000-character cap (497 T38's plan section, D6).
- **Taken**: the sorted crates of `run_followed_not_restarted`, and `resumed_builder_told`; then, by 497 T66, `hand in next` only where
  nothing says work is open.
- **Reopens**: a resumed builder that runs a check whole where the tree keeps its green, or one told to hand in over open work.

## A hand-in is known by its words (2026-12-20, 497 T55)

- **Weighed**: a hand-in under way found by the script's key, or by the words its run wrote down; or the refusal naming the run and its
  output.
- **Rejected**: the key: three cut hand-ins were refused as asked in other words, their own apply having changed the script.
- **Rejected**: the refusal naming the run: the same words are no longer refused, so nothing is left for it to answer.
- **Taken**: its own words, in `hand_in_followed`.
- **Reopens**: the same words refused as others, or other words taken for the same.

## The plan review's two commands are held (2026-12-21, 497 T64)

- **Weighed**: `decide` and `plan-delta` followed like the checks, or a rule telling builders how to wait on them.
- **Rejected**: a rule alone: four calls of up to 172 s had been killed while they built the tree's gate, with nothing to carry that on.
- **Taken**: both in `run_followed_not_restarted`.
- **Reopens**: another target of a builder's losing its build with its call. `make guard-messages` was found so at the time (501 T14).

## Held however it is asked (2026-12-22, 500 T89)

- **Weighed**: the guard reading the call's words alone, or the script a call runs as well; and the hold put in every target's recipe or in the
  hand-in's alone.
- **Rejected**: the call's words alone: hand-ins of three builders (498 T06, 500 T58, 500 T59), run from a script file, were killed with
  their call.
- **Rejected**: every recipe: the lane and the tiers run the checks too and must always run; the hand-in has no such caller.
- **Taken**: the script read, for `run_followed_not_restarted`, and the hand-in's own recipe, for `hand_in_followed`; `process-refs` held too, 6
  of the 57 calls that ran it alone from 2026-12-19 to 22 having taken 165 s or more (500 T89's plan section).
- **Reopens**: a hand-in killed with its call, or a held check run from a script file that starts again with its code unmoved.

## Git's longer names are no moved code (2026-12-23, 511 T84)

- **Weighed**: a longer wait between two looks, or a reading that does not change while the repository is repacked.
- **Rejected**: the longer wait: the names stood longer for minutes, and a run over code that did move should end soon. 511 T84's plan section holds
  the cause: the longer names were seen in that hour's transcripts and the effect reproduced, the repack itself inferred.
- **Taken**: whole object names, in `ended_on_moved_code_alone`.
- **Reopens**: as 494 T95's entry.

## An ident of its own (2026-12-25, 528 T07)

- **Weighed**: which decision owns the cut call's run: `EXPENSIVE_RUN_NOT_REPEATED`, `CHECKS_RERUN_ONLY_WHAT_CHANGED`, `LIVE_RUN_NOT_ABANDONED`,
  `POOL_TREES_KEPT_BUSY`, or an ident of its own; and whether the kept output goes with it.
- **Rejected**: `EXPENSIVE_RUN_NOT_REPEATED`: it says which repeat is not worth running, and holds for a run that has ended; this one keeps a
  first run from being lost. The kept output is that decision's, the same answer to a run repeated with nothing changed.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it concerns a landing's fix-up and what of a finished gate still stands.
- **Rejected**: `LIVE_RUN_NOT_ABANDONED`: it holds a session's turn over a live run, and says nothing of the run's own life.
- **Rejected**: `POOL_TREES_KEPT_BUSY` for `resumed_builder_told`: it says that the runner fills a tree, not what a resumed builder is told of the
  last one's check.
- **Taken**: this ident, its rules as the code and its sources have them; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-25-00Z/` - of 5,145 held calls in the day to 05:00Z, 1,898 were cut with their run going on. The next ask in
    the same words joined the same run 1,097 times, read an end 356 times and found another run 104 times; whether the code had moved in
    those 104 was not read.
- **Reopens**: a rule of the stand-in found in the code that neither this card nor `EXPENSIVE_RUN_NOT_REPEATED`'s holds.

## A builder's long make put in the foreground, placed here (2026-12-25, S89)

- **Weighed**: this ident, `BUILDER_STOPS_READY_TO_LAND` or `STATIC_RUNS_PER_TASK` for `background.rs`'s rewrite (468 T263), which no card
  stated.
- **Taken**: this ident, `long_make_foreground`: it too says how a long run and the call that asked for it are kept together. No behavior
  changed.
- **Rejected**: `BUILDER_STOPS_READY_TO_LAND`: its `background_held` holds the end of a turn, not the call.
- **Rejected**: `STATIC_RUNS_PER_TASK`: its `foreground_closing_refused` is about the closing checks, and points the other way.
- **Reopens**: the harness no longer stopping a background call at 10 minutes.

## One guard's suite is followed too (2026-12-26, S123)

- **Weighed**: `make guard-messages SUITE=` followed as a check is, or only told what it waits on; and its output kept for the next ask, or not.
- **Rejected**: the telling alone: three calls cut at 118, 170 and 170 s on 2026-12-25 each left the line for a compiler place and began again.
- **Rejected**: the output kept: the answer hangs on the tree's store of messages and the verdicts, so a kept red could outlive its mending.
- **Taken**: `run_followed_not_restarted` holds the `SUITE=` run; `KEY=`, `BUNDLE=`, `PRUNE=` and `REHEAD=` stay `make`'s own. The run says at
  once what it is about to do, and what it waits on 5 s in and every 30 s after.
- **Reopens**: a same-command rerun of it that starts its suite over, the code unmoved.

## A script's own scripts are read too (2026-12-28, S1937)

- **Weighed**: a further attempt after 500 T89, not enough because a plain bug: it read the scripts a call names and not those they run, and
  missed a name with an operator right after it (`bash x.sh|tail`). Weighed against it, a builder told to name its check in the call itself.
- **Rejected**: the telling: nothing shows a builder that its check was run bare until its call has killed it.
- **Taken**: each script read once, however deep, its name found beside an operator too, for `run_followed_not_restarted`. The calls it
  lost stand in S1937's plan section.
- **Reopens**: a held check run from a script that starts again with its code unmoved, a name the shell works out (`"$D/x.sh"`) among them.

## Only the scripts a call runs are read (2026-12-28, S2325)

- **Weighed**: S1937's reading of scripts held a call for up to 305 s. A limit on the files or the time spent; or reading only what is run.
- **Rejected**: a limit: it would hide the reading of files no call runs, and lose the check of a script past it.
- **Taken**: for `run_followed_not_restarted`, a shell's name or a `.` counts only where it opens its command, a comment names no script, and
  the paths found are a set. A file without `.sh` that `xargs bash` is given is no longer read.
- **Reopens**: a run of `last-run-hooks` over 5 s outside a stall of the machine, or a held check lost from a script it no longer reads.

## A green that already holds the moved documents is not asked again (2026-12-28, S2397, `unread_edit_stops_no_run`)

- **Weighed**: a further attempt after S1831, 494 T95 and S2309. 494 T95 had a followed green asked once more for what reads the moved
  documents; S1831 then had `make builder-checks` ask that itself before it ends. Not enough, because a plain bug: the two were never
  joined, so the whole command ran a second time over files its own green already held. S2309 lowered the refused runs, another cause.
- **Taken**: `unread_edit_stops_no_run` asks `builder-green.sh stands`, as the hand-in does, before it asks a `builder-checks` again.
- **Rejected**: the second run left out of the count of runs: it ran, at a median of 9.7 s.
- **Rejected**: a guard that names a missing rule as a test is written: S2312's count, taken again over 12:30Z to 21:40Z, has it spare 15 runs
  of 26 s.
- **Reopens**: a promotion red for a document that moved while a builder's check ran, in work whose green was given so.
- **Measurements**: what the runs of `make builder-checks` ended as.
  - `measurements/2026-12-28/s2397-check-runs/` - 41 of 807 runs, in 38 of 174 tasks, were the tool's own second ask.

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
