## Three more commands answered so (2026-12-21 and 2026-12-22, 497 T64, 500 T89)

- **Weighed**: `decide` and `plan-delta`, each killed by its call's time limit while the tree's tool was built, followed past the call
  as the checks are, or builders told how to wait on them; `process-refs`, cut off for the same cause, brought under the limit or
  followed too.
- **Taken**: all three followed, and so answered from their kept output as well (`last_output_answers`). An edit of the plan is a new ask.
- **Rejected**: telling builders how to wait: 497 T64 offers it and records no reason against it.
- **Rejected**: `process-refs` made shorter: its own work is about 2 s, and the rest is the building of the tool.
- **Reopens**: one of the three answered from an output its plan or its files had moved past.

## A refused batch is not run again (2026-12-20, 499 T36)

- **Weighed**: an open batch run again at each start of the runner, or held while nothing has moved.
- **Rejected**: run again: one batch ran 15 attempts over two hours, 11 of them after its first refusal and over the same two sets, the
  whole and its first half (499 T36's plan section, from the lane's log; its task line, written earlier, says 14).
- **Taken**: `refused_batch_not_rerun`. The bar of runs and minutes set beside it is no part of this decision: it holds a batch
  whose content does move.
- **Reopens**: a batch held though something it is judged by had moved.

## Two more repeats under this decision (2026-12-25, 528 T57)

- **Weighed**: for the kept output, this decision, `CHECK_OUTLIVES_ITS_CALL` and `CHECKS_RERUN_ONLY_WHAT_CHANGED`; for the refused batch,
  this one, `EJECTED_COMMITS_ONE_REPAIR`, `FOREIGN_RED_EJECTS_NOTHING` and `DEAD_RUNNER_RESTARTS_ITSELF`.
- **Taken**: this one for both, by the same rule: a long run whose answer is known is not made again. No behavior changed.
- **Rejected**: `CHECK_OUTLIVES_ITS_CALL`: it keeps a first run from being lost, and leaves a finished run's output to this one.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it chooses what a change calls for; here nothing has changed.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it rules the repair of an ejected change, and here none is ejected.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says whose the red is and when the batch forms again, not whether the same set runs twice.
- **Rejected**: `DEAD_RUNNER_RESTARTS_ITSELF`: it holds the supervisor's half, whether to start a runner.
- **Measurements**: the first run of the new part of its self-assessment.
  - `2026-12-25T07-32-43Z`: 2,052 calls answered from a kept output and 103 escaped since 2026-12-19, 4.8%; 6 batches stopped before a repeat
    since 2026-12-20, of 29 formed.
- **Reopens**: a rule of either that changes for a reason the other does not share.

## A coverage run is not refused for lines left uncovered (2026-12-28, S2165)

- **Weighed**: the GM's proposal of 2026-12-05 (RN-087): a coverage run refused at once, before any build, while a file the last run named
  uncovered has not changed, the message naming those files; against the fix-up brief alone, which has said since that day to write every
  test first. He left it to the count: "if we found that this was enough of a problem to be worth it".
- **Taken**: the brief alone, no refusal. Of 135 coverage runs in builders' and sessions' trees since 2026-12-18, 39 followed one that named
  lines; 1 began with nothing changed and 1 with nothing changed that bore on them, 1.4 minutes together and neither in a pool builder.
- **Rejected**: the refusal, in both its forms. Asked of any file left, it would have met at most 13 runs, 22.4 minutes in ten days. Asked
  of the named file itself, it refuses right work: in 12 of the 39 every gap had its tests written, in test files of their own.
- **Reopens**: runs begun with a named file and its tests both unchanged pass 10% of the coverage minutes over 50 runs that follow one naming
  lines (a GUESS; at most 5.4% of all coverage minutes over 39 such runs here).
- **Measurements**: `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-28/s2165-coverage-reruns/results.md`, with `pairs.tsv`
  beside it, a line a pair.

## The tree is read once for a key (2026-12-28, S2361)

- **Weighed**: a first attempt at the time `last-run.sh` takes around make, which S2293 gave steps of its own. A check started 228
  programs, 48 of them git: eight listings of the tree by `git status` and six `git diff`, half of the listings before make and half after,
  the crates' manifests read twice, and a `find` for each run's folder kept there. So: one look a moment; the key kept
  from the start to the end; or a watcher that says what moved.
- **Taken**: one look before make and one after, each a `git status` that gives HEAD's commit, the files that differ and the untracked ones,
  their contents named by one `git hash-object`. The worker takes the crates set apart from its call. `last_output_answers` stands as it was, save
  that `git add` alone now moves no key. A run starts some 27 programs in place of 228, 7 of them git. Both steps' lines hold their processor
  seconds, `cpu`, and each step has its row in `rust/gate/crates/checks/builder-steps.json`.
- **Rejected**: the key of the start used at the end: an edit made while the check ran would be answered as checked.
- **Rejected**: a watcher (git's fsmonitor): a process for each tree, held all day, to spare 0.25 processor seconds a look.
- **Reopens**: `run-start` and `run-keep` of `make builder-checks` together past 2.4 processor seconds at a week's median, or an output given
  for code that had moved.
- **Measurements**: 2026-12-28, five runs of a make that does nothing, old and new by turns, load 55 to 65 on 22 cores: 3.2 and 4.2 processor
  seconds a run before, 0.6 and 0.8 after; 13.4 and 8.4 s of clock before, 2.7 and 1.9 after:
  `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-28/s2361-around-make/results.md`, its scripts beside it.

## A red's whole output comes with its call (2026-12-29, S2899)

- **Weighed**: how a builder that piped a red check through `tail`, `head` or `grep` gets the rest. Of 184 answers told to builders on
  2026-12-29 before 18:00Z, 32 were a red asked again on unmoved code (17%), the kept output given each time. The GM, that day: "just by
  giving the whole output and then maybe passing a little bit of context to the session explaining what we did".
- **Taken**: `red_output_given_whole`: the stand-in names each red to its guard, which puts the output in the context after the call. It holds
  for every check the stand-in runs and the hand-in, since each loses its reason to a pipe alike.
- **Rejected**: the pipe taken off the command before it runs: the guard would have to rewrite a shell line it cannot always read, and a
  green would come whole too.
- **Rejected**: refusing a piped check: a turn spent to save one.
- **Reopens**: `red-read-again` above 8 for each 100 answers (a GUESS, half of what it was), or a red that a builder was given cut by the harness.
- **Measurements**: the answers were counted by the guard's own notice in the session transcripts written in the 17 hours before, each run
  once, by the time it says it ran; the sizes from the 189 red outputs kept in the pool trees: the middle one
  1,145 bytes, nine in ten under 3,582, the longest 8,934. 83 of them were of the last 24 hours. By the new
  rule 4 of 4 asked again would have come with their first call, and 31 of 66 not asked again too, some 420 tokens each:
  `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-29/s2899-red-outputs/results.md`.

## An escape is counted for a red only over a kept red (2026-12-29, S2935)

- **Weighed**: a further attempt after S2899, not enough because its own figure counted what it could not move. Its first look read
  `unbroken`, `last-run-ok` for each 100 answers, at 53.8 against a line of 16; the change itself works. The figure counted each call that held the escape's word, whatever was run again, and divided by the answers from kept
  outputs, which S2899 itself was to make fewer.
- **Taken**: `red_output_given_whole` stands, its count mended: where the escape runs a check again whose output is kept for the same words and code,
  the stand-in tells the guard, which logs `kept-run-again`, and `red-run-again` for a red. S2899's `unbroken` is now `red-run-again` for each 100
  reds handed over, so its two looks to come read what it can move.
- **Rejected**: a higher line: one builder's timing script passes any.
- **Rejected**: the escape's reason read for its words: a reason is free text, and the kept output says for certain what was run again.
- **Reopens**: `red-run-again` above 5 for each 100 of `red-output-given` (a GUESS; a flaky red run again is allowed and counts in it).
- **Measurements**: 2026-12-29 from 18:11Z to 22:21Z, the guard log's 10 escapes, each read with the calls before it in its transcript: 6 timed or
  traced a check on purpose, 1 asked other words than the last run's, 2 ran a green again, and 1 a red, a flaky test, handed over whole 49 s before. 125 reds were
  handed over by 22:30Z, so 0.8 for each 100.

## A refused batch runs again under a later build of karo's tools (2027-01-01, S3545, `refused_batch_not_rerun`)

- **Weighed**: a first attempt at this trouble, which S3397 left aside by name. **The cause**: the stop compares the content of the
  candidate, as though the check were in it. In a project that karo's running build serves the check is that build's, so its mend moved
  nothing the stop looked at.
- **Taken**: a first pass's refusal names the build that made it, and stands only while that build serves the project: `repeat::mended_by`,
  read by `before` and `stopped_before`. The bar's minutes count again from such a refusal and its 6 attempts do not
  (`ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped`), so builds that mend nothing run a batch 6 times at most.
- **Rejected**: the same for a stop after green gates: it waits for the session's own answer, and `make lane-start` runs it already.
- **Rejected**: the supervisor kept alive until the build changes, in this task: it is another rule's, and is filed as a task of its own.
- **Measurements**: `measurements/2027-01-01/s3545-run-again/results.md`.
- **Reopens**: a batch run again by builds that change nothing of its check until it meets the bar.

## A crate's red stands while what it read has not moved (2027-01-01, 534 T20, `red_stands_unchanged`)

- **Weighed**: a further attempt after 489 T86, 497 T64, 500 T89, 499 T36, 528 T57 and S2081, not enough because a case was left: each answered an unmoved check by the
  whole of what was run, and the Rust checks kept a crate's greens alone. **The cause**: nothing of a red was kept by the crate's inputs.
- **Weighed**: S2081 (`RED_BATCH_SEARCH`) turned down a kept red for every run: it could outlive its mending, and the machine is to be
  asked again. The key holds every file's text; the runs that ask whether the machine causes a red are fresh, and stand on none.
- **Taken**: `red_stands_unchanged`. A coverage red waits for a second run that agrees, as a chance branch can miss a line once.
- **Rejected**: a coverage red kept at its first run, for that reason. A test red kept: the machine can cause it.
- **Measurements**: `measurements/2027-01-01/534-t20-red-stands/results.md`, and 534 T04's practice run, `specs/open/features/534-validation-back-on/measurements/2026-12-31/t04-practice-run/results.md`.
- **Reopens**: a kept red found standing over code that a fresh run passes.

## A coverage run that finds a gap runs its crate twice at once, and a crate keeps the reds of its last 8 contents (2027-01-02, 534 T32, `red_stands_unchanged`)

- **Weighed**: a further attempt after 534 T20, not enough because a case was left: a second try ran each crate with a gap again (62 crates, 212 s of
  tests, and 4 to 7 minutes of coverage), and an edit taken back had two red crates linted anew, 287 and 81 s. **The cause**: a coverage red was
  held back until two tries agreed, and one red was kept a crate.
- **Taken**: the two runs are made in the one check, so the second try runs nothing, as `specs/open/features/534-validation-back-on/measurements/2027-01-02/expected-times.md`
  asks. A line that either run reached is reached, which also ends the red of a line missed by chance. The cost: a first try's crates with a gap run their tests twice.
- **Rejected**: one run alone kept, as first written. The plan review found lines missed in one run of the practice run and reached in the next over unmoved code
  (`alive.rs` 137 and 182, `rustc.rs` 899 and 900): such a red would stand, falsely, until the code moved.
- **Rejected**: a failed test kept: the machine can cause it.
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2027-01-02/t32-red-and-quick/results.md`.
- **Reopens**: a kept coverage red found standing over code that a fresh run passes.
