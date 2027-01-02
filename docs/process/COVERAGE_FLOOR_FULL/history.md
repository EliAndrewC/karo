## The sixth trial of the coverage overhaul ends its trials (2027-01-02, 538 T10, `own_lines_own_tests`)

- **Weighed**: whether trial 6 left a big general fault, the condition of the GM's go of 2027-01-01 for the rollout.
- **Taken**: none is left: the mends of trial 5 held, and most of the time over the estimate is the crates built on three low ones the piece edited.
- **Rejected**: another trial: it would meet the same rebuilds, which no step of ours can spare.
- **Measurements**: `measurements/2027-01-01/538-trial-6/results.md`.
- **Reopens**: a piece of the rollout meets a fault that every piece would meet.

## The coverage page tells of a test's rule, of a closure never called, and of numbers that have moved (2027-01-01, 538 T26, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T22, not enough because a case was left: F538.T02 followed the page and still lost two red `make builder-checks`
  (22 tests that named no rule), a probe test in the wrong branch (`make_only_hooks/interp.rs` 429) and a first coverage run. **The cause**: the
  page is written from what each piece met, and the earlier pieces met none of these three.
- **Taken**: each on the page where the work meets it. An old list is read at its own commit by `git show`, which needs no run.
- **Rejected**: a first coverage run to renew the list: step 4's run tells what the list lacks, once the tests are written.
- **Measurements**: `measurements/2027-01-01/538-t26-page/results.md`.
- **Taken**: of the notes judged again (S3625): Answers RN-096 with `direct_route_unasked`. Answers RN-096 with `landing_tier_only`.
- **Reopens**: a later piece's report names one of the three again.

## A generic function that ran for one type is not listed for its build for another (2027-01-01, S3395, `own_lines_own_tests`)

- **Weighed**: a further attempt after S3324, not enough because a case was left: `lcov_missed` skipped the copy built for no type (`p`),
  and a copy built for a second type was still listed, as `kept` in `tier_counts.rs`. **The cause**: the report names a generic once for
  each type it is built for, and the reader counted each name as a function.
- **Taken**: each symbol is read by `rustc_demangle` and its generic arguments left out (`names.rs`); a function is listed where no name
  of it ran. A closure keeps its number, so one nothing ran is still listed.
- **Rejected**: counting a line as run where any symbol on it ran: a closure nothing ran would pass on a line that runs.
- **Rejected**: a parser of our own for the symbols: `rustc_demangle` is the compiler's own reading of them.
- **Measurements**: `measurements/2027-01-01/s3395-generics/results.md`.
- **Reopens**: a function a test of its crate runs still listed for its types, or a closure or method nothing ran passed over.

## One coverage run tells failing tests and unreached lines together, and a repeat that can tell nothing new is refused (2027-01-01, 538 T27, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T22, not enough because nothing enforced the rule: `docs/process/filling-coverage.md` told
  trial 3's builder the order and F538.T02 took 19 runs all the same. **The cause**: the command skipped the report of a crate whose
  tests failed, cut what they printed, and left the order to the reader.
- **Taken**: a red test run is reported over the profiles it wrote, every failing test is shown with its output, and in a held tree a
  run that follows one with failing tests, with nothing but their files changed and none passed since, is refused with their
  `make rust-test` line (`cover/tries.rs`), which `COVER_OK` passes.
- **Rejected**: saying so and running: the words were already there, and trial 3's builder had read them.
- **Measurements**: `measurements/2027-01-01/538-t27-runs/results.md`.
- **Reopens**: a piece of coverage work takes more than 5 coverage runs, or a refusal is escaped for a run that told something new.

## A coverage task's brief and a red tell each unreached line with its code, its function and what did not run (2027-01-01, F538.T28, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T26 and F538.T27, not enough because left by plan (a step of a job cut into steps): the page told
  how to find moved numbers by hand, and the run after it still renewed them. **The cause**: a list holds numbers alone, of an older commit.
- **Taken**: `karo_gate_comments::unreached` annotates the lines. A red says them under `  ~ ` lines, which the lane reads no unit from, and
  tells a closure never called from llvm-cov's report. A `coverage: yes` task's brief carries its list by `git diff` from the commit the
  list says it was read at (a file the list's own commit mended: from that commit) and names the file.
- **Rejected**: a coverage run by the runner before each brief: minutes for each, where a diff takes none to speak of.
- **Rejected**: the lines in the brief's block: it is held near 2,000 characters.
- **Measurements**: `measurements/2027-01-01/538-t28-list/results.md`.
- **Reopens**: a coverage piece whose first coverage run only renews its numbers, or a listed line whose code is not what was unreached.

## `make ttt` names a task that took more than 3 coverage runs (2027-01-01, 538 T29, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T27, not enough because left by plan (a step of a job cut into steps): it logs each run with
  its task in `cover-runs.jsonl` for a count that nothing made. **The cause**: nothing counted a task's runs, so the 19 of F538.T02 passed
  unseen until its transcript was read.
- **Taken**: the report counts the log's runs of each task, a refused one left out since it builds nothing, and names one over 3 (all tests,
  after the mends, to confirm) on its screen line, at the head of its page and in its checklist. Every task, not only the four told whole.
- **Rejected**: refusing a fourth run: a run with lines still open has to go, and F538.T27 already says the order from the third.
- **Reopens**: a task over 3 in the log that a report of its stretch does not name.

## A closure no test could call gives way to a plain line as the lines of five crates are tested (2027-01-01, 538 T08, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T02, not enough because left by plan (a step of a job cut into steps): this is piece 8 of 13,
  the 210 lines of `records`, `measure`, `project`, `held_git` and `tree_rules`. **The cause**: the lines landed before each crate was held
  to its own tests.
- **Taken**: a test for each line that can be reached. Where a closure ran only for a real process, its work went to a plain function
  (`lines_of`, `locked`, `answered`), or the variable is read by `karo_text::env::opt`, which a test can leave unset (`ledger_hooks.rs`).
- **Rejected**: the lines that came after the list tested here too: they are filed as F538.T31, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that neither F538.T31 nor a later task holds.

## A coverage task's named tests run on the coverage build, and its lowest crate is held to go first (2027-01-01, 538 T33, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T22, not enough because nothing enforced the rule: trial 4 (F538.T08) ran `records` and `measure`, then
  edited `project` under both. And after F538.T27, not enough because a case was left: the `make rust-test` it sends a builder to built
  63 crates a second time, 622 processor seconds. **The cause**: the coverage run and the test run each keep a folder of their own, and the order
  between crates was told and not held.
- **Taken**: after a coverage run of the same hold, `make rust-test ONLY=` builds and runs in the coverage folder (`cover/part.rs`). In a task marked
  `coverage: yes`, a crate built on another of its crates is refused until that one is clean as it stands (`cover/order.rs`).
- **Taken**: nothing for the kept folder, which compiled only what had changed: a new dependency of `karo_lane_facts` had given 15 crates new units.
- **Rejected**: every test run in the coverage folder: instrumented tests are slower, and each tree would build a second set.
- **Measurements**: `measurements/2027-01-01/538-t33-once/results.md`.
- **Reopens**: a task's `make rust-test` compiles in the ordinary folder what its coverage run had compiled, or `COVER_OK` passes the order more than twice a task.

## A closure built for a call that never comes is made by a named function as the lines of five more crates are tested (2027-01-01, 538 T09, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T08, not enough because left by plan (a step of a job cut into steps): this is piece 9 of 13,
  the 227 lines of `land_hand_in`, `lane_tier`, `split`, `lane_runner` and `process_review`. **The cause**: the lines landed before each
  crate was held to its own tests.
- **Taken**: a test for each line that can be reached. Where a closure is called only as a thread panics or a write fails, or is handed to
  what a test cannot start, a named function gives it (`lost`, `said`, `no_of`, `recorded_in`, `tick_env`), and a test calls that.
- **Taken**: a stand-in's closure that no case calls is a named function too, with one test that calls it (`no_tree` in
  `promotion_fix/tests.rs`), and a stand-in's branch that no test took is gone (`ByFile`).
- **Rejected**: the lines these crates gained after the list was read, tested here too: they are filed as F538.T39, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that neither F538.T39 nor a later task holds.

## The lines two crates gained after a piece's list was read are tested as a task of their own (2027-01-01, 538 T39, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T09, not enough because left by plan (a step of a job cut into steps): T09 filed the lines
  `land_hand_in` and `process_review` gained since 2026-12-31 as `538 T39`. **The cause**: lines land between a piece's list and its landing.
- **Taken**: a test for each. The closure on the start of a report's check is a named function (`ran` in `light.rs`), and `foreseen/asks.rs`
  takes `tick_env` of `own_tick.rs` in place of its own copy of that closure.
- **Rejected**: a test that makes `make` fail to start in `unread`: its program name is fixed, and changing `PATH` reaches the whole process.
- **Reopens**: the next validation lists more than 10 lines of these two crates that no later task brought in.

## A task's checks run the tests of a crate that coverage took on the coverage build (2027-01-01, 538 T42, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T33, not enough because a case was left: it served the filtered `make rust-test` alone, and trial 5's
  (F538.T09) `make builder-checks` built 12 crates in the ordinary folder, 173 and 193 s. **The cause**: coverage keeps a crate's tests' green only
  where no line is left and the task wrote no test there (`new_slow::owed`, 538 T38), and a coverage task writes tests in every crate it holds.
- **Taken**: in `builder-checks` and `crate-checks` each crate that a coverage run of this hold took is built and tested in the coverage folder
  (`cover/part.rs`), by the same bars, and its green kept. The page tells of the `// SLOW:` reason, the cause of the second red run.
- **Taken**: new tests are timed there too. 538 T33 held them to no time as several times slower; one by one, 13 of 779 tests were past 10 ms only
  in the coverage build and 15 only in the ordinary one.
- **Rejected**: the green of a coverage run that leaves lines, or that wrote tests, kept as it is: it times no new test and counts no real `git`.
- **Rejected**: new tests timed by the coverage run: a reason added above a test moves no key, so the next run would not see it.
- **Measurements**: `measurements/2027-01-01/538-t42-checks/results.md`.
- **Reopens**: a task's checks compile over 5 crates in the ordinary folder that its coverage took, or refuse a test as slow that the ordinary build does not.

## Only a crate's test program is built for coverage, so its dependencies come from the shared cache (2027-01-01, 538 T41, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T33, not enough because a case was left: it found that new numbers, and no sweep, made `measure`'s
  coverage run compile 27 crates, and mended nothing there. Trial 5 met it again: 24 crates, 562 s. **The cause**: coverage's flags were on every
  library of ours, though only a crate's own test program is counted, so no library was the one the shared compiler cache holds.
- **Taken**: the flags go to a compile of tests alone (`cover/instrument.rs`), and a coverage build asks the cache as any other. 43 crates in 564
  processor seconds became 67 in 145, 65 of them served, with the same answer.
- **Rejected**: instrumented libraries compiled by promotion into the cache: a second compile of every library at each promotion, for a count nobody reads.
- **Rejected**: coverage in the tree's ordinary folder: cargo cannot tell an instrumented test program from a plain one.
- **Measurements**: `measurements/2027-01-01/538-t41-first-build/results.md`.
- **Reopens**: under 60 of 100 libraries served in coverage builds (a GUESS), or a coverage red that lists a library line its crate's tests ran.

## A closure no test could call gives way to a named function as the lines of five more crates are tested (2027-01-01, 538 T10, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T09, not enough because left by plan (a step of a job cut into steps): this is piece 10 of 13,
  the 204 lines of `lane_facts`, `lane_snapshot`, `lane`, `rustc_base` and `lane_base`. **The cause**: the lines landed before each crate
  was held to its own tests.
- **Taken**: a test for each line that can be reached, the lines added since the list too where small. A closure run only as a write, a
  link or a spawn fails went to a plain function a test calls (`put_back`, `read_back`, `wrote`, `cloned`, `started`).
- **Rejected**: the closure of `eject_twice` in `lane_snapshot`'s `red.rs`, added since the list, tested here too: it is filed, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that no later task brought in.

## The one closure of `eject_twice` that no test reached is run by a test of a task pinned twice (2027-01-01, 538 T43, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because a case was left: the `ask` closure of `eject_twice` was added after that
  piece's list was read. **The cause**: a list holds the lines of one commit, and code landing after it brings its own.
- **Taken**: `a_task_pinned_before_is_asked_of_the_round_arbiter` hands a task in twice, with an earlier `eject` line, and reads the
  round arbiter's ask on the owed line.
- **Rejected**: lifting the closure to a named function: a test of the whole ejection reaches it, in a world that was already there.
- **Reopens**: `red.rs` of `lane_snapshot` is listed for these lines again.

## A failure closure at several sites is made by one named function as the lines of three more crates are tested (2027-01-01, 538 T03, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): piece 3 holds three other
  crates. **The cause**: a closure in `map_err` or `or_else` that runs only on a failure or in the gate's own program is a function no test calls.
- **Taken**: in `lane_dispatch` the failures' words are made by `said`, `shown` and `at` of `failed.rs`, each tested once for all its sites, as
  `at_path`, `named` and `said_of` are in `task_add`; the `gate::exe()` closures are one choice on values, `in_program`, tested in the gate's program and out of it. Every line of the three crates is run.
- **Rejected**: a fixture for each failing write: most need a filing driven to a failing system call.
- **Rejected**: filing the lines whose sweeps run on threads as a task of their own: a run at an hour's poll tells them by what it does.
- **Reopens**: the next validation lists more than 10 lines of these three crates that no later task brought in.

## A branch or a closure that no test could reach gives way to plain code as the lines of four crates are tested (2027-01-02, 538 T04, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): piece 4 of 13, 249 lines of `lane_watch`,
  `measure_usage`, `review_ledger` and `event_log`. **The cause**: these lines stand in branches of a failed write, a torn line or an empty list, and no test gave one.
- **Taken**: each line of the list is run by a test of its crate. What no test could reach went: two dead branches of `make ttt` (`ttt.rs`, `why.rs`)
  with the word `make-tried`, the refusal in `fate` where git lists no worktrees, now one condition, and closures of a failed read or of the live watch,
  which are made by functions a test calls (`not_read`, `outrunning`).
- **Rejected**: testing here the lines that came into `lane_watch` and `measure_usage` after the list was read: F538.T46 holds them, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these four crates that neither F538.T46 nor a later task holds.

## A failure closure that no test could reach shares a named function with one a test does as the lines of four more crates are tested (2027-01-02, 538 T05, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T04, not enough because left by plan (a step of a job cut into steps): piece 5 of 13, 231 lines of `karo_queue`,
  `karo_gate_checks`, `trials` and `task_tick`. **The cause**: these lines stand in closures of a failed read, write or thread and in branches of a file
  that is gone or malformed, and no test gave one.
- **Taken**: each line of the list is run by a test of its crate. Where a test cannot bring the failure about, its closure became a function that a test
  calls or that a reached failure shares (`joined` in `checks.rs` and in `late.rs`, `told` in `outside_sets.rs`, `or_raised` in `tick.rs`, `unfiled` in `opened.rs`).
- **Rejected**: testing here the lines that came into `karo_queue`, `karo_gate_checks` and `task_tick` after the list was read: F538.T47 holds them, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these four crates that neither F538.T47 nor a later task holds.

## Piece 6 is handed in with what its tests reach, and the rest filed as a task of its own (2027-01-01, 538 T06, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T03, not enough because left by plan (a step of a job cut into steps): piece 6 holds five other
  crates. **The cause**: a closure that runs only on a failure, and code landed after a list was read (`brought` of `after_script.rs`).
- **Taken**: the lines of `hooks`, `programs/common` and most of `plan` are tested; `pace`, `land_carry` and the rest of `plan` are F538.T48.
- **Rejected**: one hand-in for all five crates: its size fills a builder's context.
- **Reopens**: the next validation lists more than 10 lines of `hooks` or `programs/common` that no later task brought in.
